use std::io::{self, Write};

use super::buffer::ByteBuffer;
use crate::renderer::Frame;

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
    let mut buffer = ByteBuffer::new(output);
    for row in frame.rows() {
        let bytes = row.iter().map(|glyph| glyph.as_byte());
        buffer.extend(bytes.chain(std::iter::once(b'\n')))?;
    }
    buffer.finish()
}
