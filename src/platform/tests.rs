use super::*;

#[test]
fn dimensions_must_be_positive() {
    for (columns, rows) in [(0, 0), (0, 24), (80, 0), (-1, 24), (80, -1)] {
        assert_eq!(
            checked_size(columns, rows).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }
    assert_eq!(checked_size(1, 1).unwrap(), (1, 1));
}

#[cfg(target_os = "windows")]
#[test]
fn windows_counts_visible_cells_from_inclusive_window_coordinates() {
    use windows_sys::Win32::System::Console::SMALL_RECT;

    let mut window = SMALL_RECT {
        Left: 9,
        Top: 500,
        Right: 88,
        Bottom: 523,
    };
    assert_eq!(window_size(window).unwrap(), (80, 24));
    window.Right = window.Left;
    window.Bottom = window.Top;
    assert_eq!(window_size(window).unwrap(), (1, 1));
    window.Right -= 1;
    assert_eq!(
        window_size(window).unwrap_err().kind(),
        io::ErrorKind::InvalidData
    );
}

#[cfg(target_os = "linux")]
#[test]
fn linux_reads_character_dimensions_from_a_pseudoterminal() {
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::ptr;

    let mut size = libc::winsize {
        ws_row: 37,
        ws_col: 123,
        ws_xpixel: 984,
        ws_ypixel: 592,
    };
    let (mut master, mut slave) = (-1, -1);
    // SAFETY: Both descriptor slots are writable, the size lives through
    // the call, and no name buffer or custom terminal settings are requested.
    let result = unsafe {
        libc::openpty(
            &mut master,
            &mut slave,
            ptr::null_mut(),
            ptr::null_mut(),
            &raw mut size,
        )
    };
    assert_eq!(result, 0, "openpty failed: {}", io::Error::last_os_error());
    // SAFETY: A successful openpty transfers ownership of two distinct fds.
    let (master, slave) = unsafe { (OwnedFd::from_raw_fd(master), OwnedFd::from_raw_fd(slave)) };
    assert_eq!(linux_size(slave.as_raw_fd()).unwrap(), (123, 37));

    for (columns, rows) in [(0, 0), (1, 1), (80, 24)] {
        size.ws_col = columns;
        size.ws_row = rows;
        // SAFETY: Only this test owns the PTY. TIOCSWINSZ reads a valid
        // winsize from the supplied pointer during the call.
        let result = unsafe { libc::ioctl(master.as_raw_fd(), libc::TIOCSWINSZ, &raw const size) };
        assert_eq!(result, 0, "resize failed: {}", io::Error::last_os_error());
        let measured = linux_size(slave.as_raw_fd());
        if columns == 0 {
            assert_eq!(measured.unwrap_err().kind(), io::ErrorKind::InvalidData);
        } else {
            assert_eq!(measured.unwrap(), (usize::from(columns), usize::from(rows)));
        }
    }
}
