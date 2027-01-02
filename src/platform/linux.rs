use std::io;
use std::mem::MaybeUninit;
use std::os::fd::{AsFd, AsRawFd, OwnedFd};

const LOCAL_FLAGS: libc::tcflag_t = libc::ICANON | libc::ECHO | libc::ECHONL | libc::IEXTEN;
const INPUT_FLAGS: libc::tcflag_t = libc::IXON | libc::ICRNL | libc::INLCR | libc::IGNCR;

pub(crate) struct RawMode {
    input: OwnedFd,
    original: libc::termios,
}

impl RawMode {
    pub(crate) fn capture() -> io::Result<Self> {
        let input = io::stdin().as_fd().try_clone_to_owned()?;
        let original = attributes(&input)?;
        Ok(Self { input, original })
    }

    pub(crate) fn enable(&self) -> io::Result<()> {
        // Keep ISIG and output processing intact. A full cfmakeraw would change both.
        let mut mode = self.original;
        mode.c_lflag &= !LOCAL_FLAGS;
        mode.c_iflag &= !INPUT_FLAGS;
        mode.c_cc[libc::VMIN] = 0;
        mode.c_cc[libc::VTIME] = 0;
        self.apply(&mode)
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
        {
            return Err(io::Error::other("terminal rejected input settings"));
        }
        Ok(())
    }
}

fn attributes(input: &OwnedFd) -> io::Result<libc::termios> {
    let mut mode = MaybeUninit::zeroed();
    // SAFETY: The descriptor stays open and the pointer refers to writable storage.
    if unsafe { libc::tcgetattr(input.as_raw_fd(), mode.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: tcgetattr succeeded and filled the termios structure.
    Ok(unsafe { mode.assume_init() })
}
