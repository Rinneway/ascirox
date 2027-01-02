use std::fs::File;
use std::io::{self, Read};
use std::mem::MaybeUninit;
use std::num::NonZeroU16;
use std::os::fd::{AsFd, AsRawFd};
use std::time::Instant;

use crate::input::{KeyCode, KeyEvent, parser::Parser};

const LOCAL_FLAGS: libc::tcflag_t = libc::ICANON | libc::ECHO | libc::ECHONL | libc::IEXTEN;
const INPUT_FLAGS: libc::tcflag_t = libc::IXON | libc::ICRNL | libc::INLCR | libc::IGNCR;

pub(crate) struct RawMode {
    input: File,
    original: libc::termios,
    parser: Parser,
}

impl RawMode {
    pub(crate) fn capture() -> io::Result<Self> {
        let input = File::from(io::stdin().as_fd().try_clone_to_owned()?);
        let original = attributes(&input)?;
        Ok(Self {
            input,
            original,
            parser: Parser::default(),
        })
    }

    pub(crate) fn enable(&self, capture_ctrl_c: bool) -> io::Result<()> {
        // Keep ISIG and output processing intact. A full cfmakeraw would change both.
        let mut mode = self.original;
        mode.c_lflag &= !LOCAL_FLAGS;
        mode.c_iflag &= !INPUT_FLAGS;
        mode.c_cc[libc::VMIN] = 0;
        mode.c_cc[libc::VTIME] = 0;
        if capture_ctrl_c && mode.c_cc[libc::VINTR] == 0x03 {
            mode.c_cc[libc::VINTR] = libc::_POSIX_VDISABLE;
        }
        self.apply(&mode)
    }

    pub(crate) fn poll_event(&mut self) -> io::Result<Option<KeyEvent>> {
        Ok(self.poll_code()?.map(|code| KeyEvent {
            code,
            repeat_count: NonZeroU16::MIN,
        }))
    }

    fn poll_code(&mut self) -> io::Result<Option<KeyCode>> {
        let mut fd = libc::pollfd {
            fd: self.input.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: fd is writable and describes one live terminal. A zero
        // timeout distinguishes idle input from a disconnected terminal.
        if unsafe { libc::poll(&mut fd, 1, 0) } < 0 {
            return Err(io::Error::last_os_error());
        }
        let now = Instant::now();
        if fd.revents & libc::POLLIN != 0 {
            // VMIN and VTIME are zero. Read through the first event only,
            // leaving later keys in the terminal even if this session ends.
            let mut byte = [0];
            for _ in 0..super::POLL_LIMIT {
                match self.input.read(&mut byte) {
                    Ok(0) => break,
                    Ok(_) => {
                        if let Some(code) = self.parser.feed(byte[0], now) {
                            return Ok(Some(code));
                        }
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                    Err(e) => return Err(e),
                }
            }
        }
        if fd.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "terminal input disconnected",
            ));
        }
        Ok(self.parser.idle(now))
    }

    pub(crate) fn restore(self) -> io::Result<()> {
        self.apply(&self.original)
    }

    fn apply(&self, mode: &libc::termios) -> io::Result<()> {
        // SAFETY: The owned descriptor stays open and mode is initialized.
        // TCSANOW leaves queued input available to the reader.
        if unsafe { libc::tcsetattr(self.input.as_raw_fd(), libc::TCSANOW, mode) } != 0 {
            return Err(io::Error::last_os_error());
        }

        // tcsetattr can succeed after applying only some requested changes.
        let actual = attributes(&self.input)?;
        if (actual.c_lflag ^ mode.c_lflag) & LOCAL_FLAGS != 0
            || (actual.c_iflag ^ mode.c_iflag) & INPUT_FLAGS != 0
            || actual.c_cc[libc::VMIN] != mode.c_cc[libc::VMIN]
            || actual.c_cc[libc::VTIME] != mode.c_cc[libc::VTIME]
            || actual.c_cc[libc::VINTR] != mode.c_cc[libc::VINTR]
        {
            return Err(io::Error::other("terminal rejected input settings"));
        }
        Ok(())
    }
}

fn attributes(input: &File) -> io::Result<libc::termios> {
    let mut mode = MaybeUninit::zeroed();
    // SAFETY: The descriptor stays open and the pointer refers to writable storage.
    if unsafe { libc::tcgetattr(input.as_raw_fd(), mode.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: tcgetattr succeeded and filled the termios structure.
    Ok(unsafe { mode.assume_init() })
}
