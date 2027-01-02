use std::io::ErrorKind;

use super::*;
use crate::camera::{Camera, Perspective};
use crate::math::{Point, UnitQuat};
use crate::renderer::{Glyph, Renderer, Viewport};

const START: &[u8] = b"\x1b[?1049h\x1b[?25l\x1b[2J\x1b[H";
const END: &[u8] = b"\x1b[?25h\x1b[?1049l";

/// Record accepted bytes and inject a single write or flush failure.
#[derive(Default)]
struct Recorder {
    bytes: Vec<u8>,
    flushes: usize,
    writes: usize,
    fail_at_byte: Option<usize>,
    fail_at_flush: Option<usize>,
}

impl Write for Recorder {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.writes += 1;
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

fn renderer(width: usize, height: usize) -> Renderer {
    Renderer::new(Viewport::new(width, height).unwrap()).unwrap()
}

fn dots(renderer: &mut Renderer) -> Frame<'_> {
    fill(renderer, b'.')
}

fn fill(renderer: &mut Renderer, byte: u8) -> Frame<'_> {
    let lens = Perspective::new(std::f32::consts::FRAC_PI_2, 1.0, 0.1, 10.0).unwrap();
    let camera = Camera::from_pose(Point::new(0.0, 0.0, 0.0), UnitQuat::IDENTITY, lens).unwrap();
    renderer
        .begin_frame(&camera, Glyph::new(byte).unwrap())
        .finish()
        .unwrap()
}

#[test]
fn frames_larger_than_one_encoder_block_are_submitted_together_and_reuse_storage() {
    let mut grid = renderer(100, 40);
    let frame = dots(&mut grid);
    let mut session = Terminal::enter(Recorder::default()).unwrap();
    let initial_writes = session.output.writes;
    session.present(frame).unwrap();
    let capacity = session.buffer.capacity();
    let previous_capacity = session.previous.capacity();
    let first = session.buffer.clone();
    assert!(session.buffer.len() > 4096);
    let next = fill(&mut grid, b'#');
    session.present(next).unwrap();
    assert_eq!(session.buffer.capacity(), capacity);
    assert_eq!(session.previous.capacity(), previous_capacity);
    assert_eq!(session.previous, next.glyphs());
    assert_eq!(session.output.writes, initial_writes + 2);
    assert_eq!(session.output.flushes, 3);
    assert_eq!(
        &session.output.bytes[START.len()..],
        [first.as_slice(), &session.buffer].concat()
    );
}

#[test]
fn identical_frames_skip_both_writes_and_flushes() {
    let mut grid = renderer(4, 2);
    let mut session = Terminal::enter(Recorder::default()).unwrap();
    session.present(dots(&mut grid)).unwrap();
    let writes = session.output.writes;
    for _ in 0..3 {
        session.present(dots(&mut grid)).unwrap();
    }
    assert_eq!(session.output.writes, writes);
    assert_eq!(session.output.flushes, 2);
    session.present(fill(&mut grid, b'#')).unwrap();
    assert_eq!(session.output.writes, writes + 1);
    assert_eq!(session.output.flushes, 3);
}

#[test]
fn invalid_frames_never_send_a_clear_or_change_the_previous_size() {
    let mut grid = renderer(2, 1);
    let frame = dots(&mut grid);
    let mut session = Terminal::enter(Recorder::default()).unwrap();
    session.present(frame).unwrap();
    let error = session.present(dots(&mut renderer(32768, 1))).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    assert_eq!(session.output.flushes, 2);
    session.present(frame).unwrap();
    assert_eq!(&session.output.bytes[START.len()..], b"\x1b[1;1H..");
    assert_eq!(session.output.flushes, 2);
}

#[test]
fn invalidation_waits_for_a_valid_frame_and_clears_only_once() {
    let mut grid = renderer(2, 1);
    let frame = dots(&mut grid);
    let mut session = Terminal::enter(Recorder::default()).unwrap();
    session.present(frame).unwrap();
    let writes = session.output.writes;
    session.invalidate();
    session.invalidate();
    let error = session.present(dots(&mut renderer(32768, 1))).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    assert_eq!(session.output.writes, writes);
    assert_eq!(session.output.flushes, 2);

    session.present(frame).unwrap();
    session.present(frame).unwrap();
    assert_eq!(
        &session.output.bytes[START.len()..],
        b"\x1b[1;1H..\x1b[2J\x1b[1;1H.."
    );
}

#[test]
fn a_partial_first_frame_forces_a_clear_on_the_next_valid_frame_only() {
    let mut writer = Recorder {
        fail_at_byte: Some(START.len() + 3),
        ..Recorder::default()
    };
    let mut session = Terminal::enter(&mut writer).unwrap();
    let mut grid = renderer(2, 1);
    let frame = dots(&mut grid);
    let error = session.present(frame).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::BrokenPipe);
    assert_eq!(session.last_size, None);
    assert!(session.previous.is_empty());
    assert_eq!(session.output.flushes, 1);
    session.present(frame).unwrap();
    session.present(frame).unwrap();
    session.finish().unwrap();
    assert_eq!(
        writer.bytes,
        [START, b"\x1b[1\x1b[2J\x1b[1;1H..", END].concat()
    );
}

#[test]
fn a_failed_update_preserves_the_snapshot_and_forces_a_redraw_even_on_a_match() {
    for failure in [ErrorKind::BrokenPipe, ErrorKind::PermissionDenied] {
        let mut grid = renderer(3, 1);
        let mut session = Terminal::enter(Recorder::default()).unwrap();
        session.present(dots(&mut grid)).unwrap();
        if failure == ErrorKind::BrokenPipe {
            session.output.fail_at_byte = Some(session.output.bytes.len() + 7);
        } else {
            session.output.fail_at_flush = Some(3);
        }
        let error = session.present(fill(&mut grid, b'#')).unwrap_err();
        assert_eq!(error.kind(), failure);
        assert_eq!(session.previous, [Glyph::new(b'.').unwrap(); 3]);
        let offset = session.output.bytes.len();
        session.present(dots(&mut grid)).unwrap();
        session.present(dots(&mut grid)).unwrap();
        assert_eq!(&session.output.bytes[offset..], b"\x1b[2J\x1b[1;1H...");
    }
}

#[test]
fn a_failed_flush_does_not_commit_a_resize_and_recovery_clears_the_old_size() {
    let mut writer = Recorder {
        fail_at_flush: Some(3),
        ..Recorder::default()
    };
    let mut session = Terminal::enter(&mut writer).unwrap();
    let mut grid = renderer(2, 1);
    let original = dots(&mut grid);
    session.present(original).unwrap();
    let error = session.present(dots(&mut renderer(1, 1))).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    assert_eq!(session.last_size, Some((2, 1)));
    assert_eq!(session.previous, original.glyphs());
    session.present(original).unwrap();
    session.finish().unwrap();
    assert_eq!(
        writer.bytes,
        [
            START,
            b"\x1b[1;1H..\x1b[2J\x1b[1;1H.\x1b[2J\x1b[1;1H..",
            END
        ]
        .concat()
    );
    assert_eq!(writer.flushes, 5);
}
