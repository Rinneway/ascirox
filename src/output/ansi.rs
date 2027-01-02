use std::io::{self, Write};

use super::buffer::ByteBuffer;
use crate::renderer::Frame;

// Keep one-based cursor coordinates within the Windows console's signed range.
pub(super) const MAX_COORDINATE: usize = 32_767;

/// A zero-based cell in a terminal grid, measured from the top left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellPosition {
    /// Column, increasing to the right.
    pub x: usize,
    /// Row, increasing downwards.
    pub y: usize,
}

impl CellPosition {
    /// Creates a position at column `x` and row `y`.
    pub const fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }
}

/// Writes an ASCII frame with an absolute ANSI cursor position before each row.
///
/// The top-left cell lands at `origin`. All spaces are preserved. No line breaks
/// are added. The caller chooses a fitting area, handles wrapping at the right
/// edge and flushes the writer. This function never queries the terminal.
///
/// # Examples
///
/// Write two rows of dots starting at column 4, row 2 (zero-based).
///
/// ```rust
/// use ascirox::output::{CellPosition, write_ansi_frame};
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
/// write_ansi_frame(&mut bytes, frame, CellPosition::new(4, 2))?;
/// assert_eq!(bytes, b"\x1b[3;5H...\x1b[4;5H...");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns [`io::ErrorKind::InvalidInput`] before writing if any cell would
/// exceed ANSI row or column 32,767 (one-based), including arithmetic overflow.
/// A writer error may leave a partial frame in the destination.
pub fn write_ansi_frame<W: Write + ?Sized>(
    output: &mut W,
    frame: Frame<'_>,
    origin: CellPosition,
) -> io::Result<()> {
    // The exclusive zero-based end is also the last one-based coordinate.
    let fits = |offset: usize, count| {
        offset
            .checked_add(count)
            .is_some_and(|end| end <= MAX_COORDINATE)
    };
    if !fits(origin.x, frame.width()) || !fits(origin.y, frame.height()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "frame exceeds the ANSI coordinate limit of 32767",
        ));
    }

    let mut buffer = ByteBuffer::new(output);
    let column = origin.x + 1;
    for (index, glyphs) in frame.rows().enumerate() {
        let row = origin.y + index + 1;
        let mut command = io::Cursor::new([0; b"\x1b[32767;32767H".len()]);
        write!(command, "\x1b[{row};{column}H")?;
        let prefix = &command.get_ref()[..command.position() as usize];
        buffer.extend(prefix.iter().copied())?;
        buffer.extend(glyphs.iter().map(|glyph| glyph.as_byte()))?;
    }
    buffer.finish()
}
