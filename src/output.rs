//! Query the terminal grid and write rendered frames to byte streams.

use std::io::{self, Write};

use crate::renderer::Frame;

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

/// Writes a frame as plain ASCII, from the top row to the bottom.
///
/// Each row keeps all spaces and ends with a single LF (`\n`), including
/// the last row. The function writes at the current position, adds no
/// terminal control sequences and leaves flushing to the caller.
///
/// # Examples
///
/// Write a 3 × 2 frame filled with dots to a byte vector.
///
/// ```rust
/// use ascirox::output::write_frame;
/// # use ascirox::camera::{Camera, Perspective};
/// # use ascirox::math::{Point, UnitQuat};
/// # use ascirox::renderer::{Glyph, Renderer, Viewport};
/// # let grid = Viewport::new(3, 2)?;
/// # let lens = Perspective::new(std::f32::consts::FRAC_PI_2, grid.aspect_ratio(), 0.1, 10.0)?;
/// # let camera = Camera::from_pose(Point::new(0.0, 0.0, 0.0), UnitQuat::IDENTITY, lens)?;
/// # let mut renderer = Renderer::new(grid)?;
/// # let pass = renderer.begin_frame(&camera, Glyph::new(b'.')?);
///
/// let frame = pass.finish()?;
/// let mut bytes = Vec::new();
/// write_frame(&mut bytes, frame)?;
/// assert_eq!(bytes, b"...\n...\n");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns the error from [`Write::write_all`] if the writer cannot accept
/// the entire frame. A prefix of the frame may already have been written.
pub fn write_frame<W: Write + ?Sized>(output: &mut W, frame: Frame<'_>) -> io::Result<()> {
    let mut buffer = [0; 4096];
    let mut len = 0;
    for row in frame.rows() {
        let bytes = row.iter().map(|glyph| glyph.as_byte());
        for byte in bytes.chain(std::iter::once(b'\n')) {
            buffer[len] = byte;
            len += 1;
            if len == buffer.len() {
                output.write_all(&buffer)?;
                len = 0;
            }
        }
    }
    output.write_all(&buffer[..len])
}
