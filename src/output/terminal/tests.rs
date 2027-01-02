use std::io::ErrorKind;

use super::*;

const START: &[u8] = b"\x1b[?1049h\x1b[?25l\x1b[2J\x1b[H";
const END: &[u8] = b"\x1b[?25h\x1b[?1049l";

/// Record accepted bytes and inject a single write or flush failure.
#[derive(Default)]
struct Recorder {
    bytes: Vec<u8>,
    flushes: usize,
    fail_at_byte: Option<usize>,
    fail_at_flush: Option<usize>,
}

impl Write for Recorder {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let mut count = data.len();
        if let Some(limit) = self.fail_at_byte {
            if self.bytes.len() == limit {
                self.fail_at_byte = None;
                return Err(ErrorKind::BrokenPipe.into());
            }
            count = count.min(limit - self.bytes.len());
        }
        self.bytes.extend_from_slice(&data[..count]);
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.flushes += 1;
        if self.fail_at_flush == Some(self.flushes) {
            return Err(ErrorKind::PermissionDenied.into());
        }
        Ok(())
    }
}

#[test]
fn finish_and_drop_each_restore_once() {
    for explicit in [true, false] {
        let mut writer = Recorder::default();
        let session = Terminal::enter(&mut writer).unwrap();
        assert_eq!(session.output.bytes, START);
        assert_eq!(session.output.flushes, 1);
        if explicit {
            session.finish().unwrap();
        } else {
            drop(session);
        }
        assert_eq!(writer.bytes, [START, END].concat());
        assert_eq!(writer.flushes, 2);
    }
}

#[test]
fn an_interrupted_setup_restores_after_every_possible_prefix() {
    for limit in 0..START.len() {
        let mut writer = Recorder {
            fail_at_byte: Some(limit),
            fail_at_flush: Some(1),
            ..Recorder::default()
        };
        let error = Terminal::enter(&mut writer).err().unwrap();
        assert_eq!(error.kind(), ErrorKind::BrokenPipe);
        assert_eq!(writer.bytes, [&START[..limit], END].concat());
        assert_eq!(writer.flushes, 1);
    }
}

#[test]
fn failed_initial_flush_also_restores() {
    let mut writer = Recorder {
        fail_at_flush: Some(1),
        ..Recorder::default()
    };
    let error = Terminal::enter(&mut writer).err().unwrap();
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    assert_eq!(writer.bytes, [START, END].concat());
    assert_eq!(writer.flushes, 2);
}

#[test]
fn finish_attempts_remaining_steps_and_preserves_the_first_error() {
    for (offset, sent) in [(0, LEAVE_SCREEN), (SHOW_CURSOR.len(), SHOW_CURSOR)] {
        let mut writer = Recorder {
            fail_at_byte: Some(START.len() + offset),
            fail_at_flush: Some(2),
            ..Recorder::default()
        };
        let error = Terminal::enter(&mut writer).unwrap().finish().unwrap_err();
        assert_eq!(error.kind(), ErrorKind::BrokenPipe);
        assert_eq!(writer.bytes, [START, sent].concat());
        assert_eq!(writer.flushes, 2);
    }
}

#[test]
fn finish_reports_a_final_flush_failure_without_replaying_commands() {
    let mut writer = Recorder {
        fail_at_flush: Some(2),
        ..Recorder::default()
    };
    let error = Terminal::enter(&mut writer).unwrap().finish().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    assert_eq!(writer.bytes, [START, END].concat());
    assert_eq!(writer.flushes, 2);
}

#[test]
fn early_return_keeps_the_application_error_even_if_cleanup_fails() {
    fn run(writer: &mut Recorder) -> io::Result<()> {
        let _session = Terminal::enter(writer)?;
        Err(io::Error::from(ErrorKind::InvalidInput))?;
        Ok(())
    }
    let mut writer = Recorder {
        fail_at_flush: Some(2),
        ..Recorder::default()
    };
    assert_eq!(
        run(&mut writer).unwrap_err().kind(),
        ErrorKind::InvalidInput
    );
    assert_eq!(writer.bytes, [START, END].concat());
    assert_eq!(writer.flushes, 2);
}

#[test]
#[cfg(panic = "unwind")]
fn unwinding_attempts_cleanup_without_panicking_on_io_errors() {
    let mut writer = Recorder {
        fail_at_flush: Some(2),
        ..Recorder::default()
    };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _session = Terminal::enter(&mut writer).unwrap();
        panic!("application panic");
    }));
    assert!(result.is_err());
    assert_eq!(writer.bytes, [START, END].concat());
    assert_eq!(writer.flushes, 2);
}
