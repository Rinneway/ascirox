use std::io::{self, Write};

use super::buffer::ByteBuffer;
use crate::renderer::{Frame, Glyph};

// Keep one-based cursor coordinates within the Windows console's signed range.
pub(super) const MAX_COORDINATE: usize = 32_767;
pub(super) const MAX_CURSOR_LEN: usize = b"\x1b[32767;32767H".len();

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
    validate_frame(frame, origin)?;
    write_rows(output, frame, origin)
}

// Both full-frame callers validate the rectangle before writing anything.
pub(super) fn write_rows<W: Write + ?Sized>(
    output: &mut W,
    frame: Frame<'_>,
    origin: CellPosition,
) -> io::Result<()> {
    let mut buffer = ByteBuffer::new(output);
    for (index, glyphs) in frame.rows().enumerate() {
        let start = CellPosition::new(origin.x, origin.y + index);
        write_span(&mut buffer, start, glyphs)?;
    }
    buffer.finish()
}

pub(super) fn validate_frame(frame: Frame<'_>, origin: CellPosition) -> io::Result<()> {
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

    Ok(())
}

// The caller validates the whole frame before emitting any spans.
pub(super) fn write_span<W: Write + ?Sized>(
    buffer: &mut ByteBuffer<'_, W>,
    start: CellPosition,
    glyphs: &[Glyph],
) -> io::Result<()> {
    let mut command = [0; MAX_CURSOR_LEN];
    buffer.extend(cursor_command(start, &mut command).iter().copied())?;
    buffer.extend(glyphs.iter().map(|glyph| glyph.as_byte()))
}

// Build ESC [ row ; column H from the end so each number needs only one pass.
fn cursor_command(start: CellPosition, bytes: &mut [u8; MAX_CURSOR_LEN]) -> &[u8] {
    let mut i = bytes.len();
    for (mut value, suffix) in [(start.x + 1, b'H'), (start.y + 1, b';')] {
        i -= 1;
        bytes[i] = suffix;
        while value != 0 {
            i -= 1;
            bytes[i] = b'0' + (value % 10) as u8;
            value /= 10;
        }
    }
    bytes[i - 2..i].copy_from_slice(b"\x1b[");
    &bytes[i - 2..]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_commands_match_decimal_formatting_across_the_supported_range() {
        let mut bytes = [0; MAX_CURSOR_LEN];
        for x in 0..MAX_COORDINATE {
            let y = MAX_COORDINATE - 1 - x;
            let expected = format!("\x1b[{};{}H", y + 1, x + 1);
            assert_eq!(
                cursor_command(CellPosition::new(x, y), &mut bytes),
                expected.as_bytes()
            );
        }
    }
}
