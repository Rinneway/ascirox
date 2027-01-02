use std::io;
use std::os::windows::io::{AsHandle, AsRawHandle, OwnedHandle};

use windows_sys::Win32::System::Console::{
    CONSOLE_MODE, ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, GetConsoleMode,
    GetNumberOfConsoleInputEvents, SetConsoleMode,
};

pub(crate) struct RawMode {
    input: OwnedHandle,
    original: CONSOLE_MODE,
}

impl RawMode {
    pub(crate) fn capture() -> io::Result<Self> {
        let input = io::stdin().as_handle().try_clone_to_owned()?;
        let handle = input.as_raw_handle();
        let mut count = 0;
        let mut original = 0;
        // GetConsoleMode also accepts output handles. Check for a console
        // input buffer first, without consuming any queued events.
        // SAFETY: The handle stays open and both output pointers are writable.
        if unsafe {
            GetNumberOfConsoleInputEvents(handle, &mut count) == 0
                || GetConsoleMode(handle, &mut original) == 0
        } {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { input, original })
    }

    pub(crate) fn enable(&self) -> io::Result<()> {
        // Preserve the console's Ctrl+C policy and all unrelated input flags.
        self.apply(self.original & !(ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT))
    }

    pub(crate) fn restore(self) -> io::Result<()> {
        self.apply(self.original)
    }

    fn apply(&self, mode: CONSOLE_MODE) -> io::Result<()> {
        // SAFETY: The owned handle keeps the original input buffer alive.
        if unsafe { SetConsoleMode(self.input.as_raw_handle(), mode) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}
