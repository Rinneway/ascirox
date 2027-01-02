use std::io;

#[cfg(any(target_os = "windows", target_os = "linux"))]
const POLL_LIMIT: u32 = 32;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
pub(crate) use linux::RawMode;
#[cfg(target_os = "windows")]
pub(crate) use windows::RawMode;

#[cfg(all(test, any(target_os = "windows", target_os = "linux")))]
mod tests;

#[cfg(any(target_os = "windows", target_os = "linux"))]
fn checked_size(columns: i32, rows: i32) -> io::Result<(usize, usize)> {
    if columns <= 0 || rows <= 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "terminal dimensions must be positive",
        ));
    }
    Ok((columns as usize, rows as usize))
}

#[cfg(target_os = "windows")]
fn window_size(
    window: windows_sys::Win32::System::Console::SMALL_RECT,
) -> io::Result<(usize, usize)> {
    // Both endpoints are inclusive. Widen before subtracting the signed coordinates.
    checked_size(
        i32::from(window.Right) - i32::from(window.Left) + 1,
        i32::from(window.Bottom) - i32::from(window.Top) + 1,
    )
}

#[cfg(target_os = "windows")]
pub(crate) fn terminal_size() -> io::Result<(usize, usize)> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::Console::{
        CONSOLE_SCREEN_BUFFER_INFO, GetConsoleScreenBufferInfo,
    };

    let stdout = io::stdout();
    let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
    // SAFETY: stdout stays alive and the API writes to a valid, exclusive
    // output structure only for the duration of this call.
    if unsafe { GetConsoleScreenBufferInfo(stdout.as_raw_handle(), &mut info) } == 0 {
        return Err(io::Error::last_os_error());
    }
    window_size(info.srWindow)
}

#[cfg(target_os = "linux")]
pub(crate) fn terminal_size() -> io::Result<(usize, usize)> {
    linux_size(libc::STDOUT_FILENO)
}

#[cfg(target_os = "linux")]
fn linux_size(fd: std::os::fd::RawFd) -> io::Result<(usize, usize)> {
    let mut size = libc::winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: TIOCGWINSZ expects a writable winsize pointer. The kernel
    // borrows it only for this call and does not take ownership of the fd.
    if unsafe { libc::ioctl(fd, libc::TIOCGWINSZ, &raw mut size) } == -1 {
        return Err(io::Error::last_os_error());
    }
    checked_size(i32::from(size.ws_col), i32::from(size.ws_row))
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub(crate) fn terminal_size() -> io::Result<(usize, usize)> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub(crate) enum RawMode {}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
impl RawMode {
    pub(crate) fn capture() -> io::Result<Self> {
        Err(io::ErrorKind::Unsupported.into())
    }

    pub(crate) fn enable(&self, _capture_ctrl_c: bool) -> io::Result<()> {
        match *self {}
    }

    pub(crate) fn poll_event(&mut self) -> io::Result<Option<crate::input::KeyEvent>> {
        match *self {}
    }

    pub(crate) fn restore(self) -> io::Result<()> {
        match self {}
    }
}
