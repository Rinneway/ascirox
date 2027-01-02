//! Query the terminal grid and write rendered frames to byte streams.

mod ansi;
mod buffer;
#[cfg(test)]
mod diff;
mod plain;
mod resize;
mod terminal;

use std::io;

pub use ansi::{CellPosition, write_ansi_frame};
pub use plain::write_frame;
pub use resize::available_frame_size;
pub use terminal::Terminal;

/// Returns the visible size of the terminal attached to standard output,
/// in `(columns, rows)`. Both dimensions are positive.
///
/// Each call reads the current size without changing terminal settings.
///
/// # Errors
///
/// Returns an OS error if standard output is redirected or the query fails,
/// [`io::ErrorKind::InvalidData`] for an empty or invalid grid, and
/// [`io::ErrorKind::Unsupported`] on platforms other than Windows and Linux.
pub fn terminal_size() -> io::Result<(usize, usize)> {
    crate::platform::terminal_size()
}
