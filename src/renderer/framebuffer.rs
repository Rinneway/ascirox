use std::alloc::Layout;

use super::{Glyph, Viewport};

/// A read-only view of a frame, with the origin at the top left.
///
/// Copies share the same cells. To keep the contents after the buffer is
/// reused, copy them with `frame.glyphs().to_vec()`.
///
/// ```compile_fail
/// use ascirox::renderer::{Frame, Glyph};
/// fn overwrite(frame: Frame<'_>) {
///     frame.glyphs()[0] = Glyph::SPACE;
/// }
/// ```
///
/// ```compile_fail
/// use ascirox::renderer::{Frame, Glyph};
/// fn keep_forever(frame: Frame<'_>) -> &'static [Glyph] {
///     frame.glyphs()
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Frame<'a> {
    viewport: Viewport,
    glyphs: &'a [Glyph],
}

impl<'a> Frame<'a> {
    /// The grid dimensions and physical cell proportions of this frame.
    pub const fn viewport(&self) -> Viewport {
        self.viewport
    }

    /// Number of columns.
    pub const fn width(&self) -> usize {
        self.viewport.width()
    }

    /// Number of rows.
    pub const fn height(&self) -> usize {
        self.viewport.height()
    }

    /// Returns the glyph at column `x` and row `y`, or `None` outside the grid.
    pub fn get(&self, x: usize, y: usize) -> Option<Glyph> {
        if x >= self.width() || y >= self.height() {
            return None;
        }
        Some(self.glyphs[y * self.width() + x])
    }

    /// Borrows all cells in row-major order without line separators.
    pub const fn glyphs(&self) -> &'a [Glyph] {
        self.glyphs
    }

    /// Borrows each row from top to bottom without copying its cells.
    pub fn rows(&self) -> impl ExactSizeIterator<Item = &'a [Glyph]> + use<'a> {
        self.glyphs.chunks_exact(self.width())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FramebufferError {
    SizeOverflow,
    AllocationFailed,
}

/// Both arrays use the same row-major index for a cell.
pub(super) struct Framebuffer {
    viewport: Viewport,
    glyphs: Vec<Glyph>,
    depths: Vec<f32>,
}

impl Framebuffer {
    pub(super) fn new(viewport: Viewport) -> Result<Self, FramebufferError> {
        let len = viewport
            .width()
            .checked_mul(viewport.height())
            .ok_or(FramebufferError::SizeOverflow)?;
        // Depths are the larger array. Check its byte size before allocating either.
        Layout::array::<f32>(len).map_err(|_| FramebufferError::SizeOverflow)?;

        let mut glyphs = Vec::new();
        let mut depths = Vec::new();
        glyphs
            .try_reserve_exact(len)
            .map_err(|_| FramebufferError::AllocationFailed)?;
        depths
            .try_reserve_exact(len)
            .map_err(|_| FramebufferError::AllocationFailed)?;
        glyphs.resize(len, Glyph::SPACE);
        depths.resize(len, f32::INFINITY);
        Ok(Self {
            viewport,
            glyphs,
            depths,
        })
    }

    pub(super) fn clear(&mut self, background: Glyph) {
        self.glyphs.fill(background);
        self.depths.fill(f32::INFINITY);
    }

    pub(super) fn frame(&self) -> Frame<'_> {
        Frame {
            viewport: self.viewport,
            glyphs: &self.glyphs,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_cell_starts_blank_and_beyond_the_far_plane() {
        let viewport = Viewport::with_cell_aspect(1, 1, 0.625).unwrap();
        let buffer = Framebuffer::new(viewport).unwrap();
        let frame = buffer.frame();
        assert_eq!(frame.viewport(), viewport);
        assert_eq!((frame.width(), frame.height()), (1, 1));
        assert_eq!(frame.get(0, 0), Some(Glyph::SPACE));
        assert_eq!(frame.glyphs(), &[Glyph::SPACE]);
        assert_eq!(frame.rows().len(), 1);
        assert_eq!(buffer.depths, [f32::INFINITY]);
    }

    #[test]
    fn rows_and_coordinates_use_the_same_top_left_origin() {
        let mut buffer = Framebuffer::new(Viewport::new(3, 2).unwrap()).unwrap();
        let cells = (*b"ABCDEF").map(|byte| Glyph::new(byte).unwrap());
        buffer.glyphs.copy_from_slice(&cells);
        let frame = buffer.frame();
        assert_eq!(frame.glyphs(), &cells);
        assert_eq!(frame.rows().len(), 2);
        assert!(frame.rows().eq([&cells[..3], &cells[3..]]));
        assert_eq!(frame.get(2, 0), Some(cells[2]));
        assert_eq!(frame.get(0, 1), Some(cells[3]));
        assert_eq!(frame.get(2, 1), Some(cells[5]));
    }

    #[test]
    fn invalid_coordinates_never_wrap_to_another_row_or_overflow() {
        let buffer = Framebuffer::new(Viewport::new(3, 2).unwrap()).unwrap();
        let frame = buffer.frame();
        for (x, y) in [(3, 0), (0, 2), (usize::MAX, 1), (1, usize::MAX)] {
            assert_eq!(frame.get(x, y), None);
        }
    }

    #[test]
    fn rows_borrow_the_original_storage_even_after_the_view_goes_out_of_scope() {
        let buffer = Framebuffer::new(Viewport::new(3, 2).unwrap()).unwrap();
        let mut rows = {
            let frame = buffer.frame();
            let copy = frame;
            assert!(std::ptr::eq(copy.glyphs(), buffer.glyphs.as_slice()));
            frame.rows()
        };
        assert!(std::ptr::eq(rows.next().unwrap(), &buffer.glyphs[..3]));
        assert!(std::ptr::eq(rows.next().unwrap(), &buffer.glyphs[3..]));
        assert_eq!(rows.next(), None);
    }

    #[test]
    fn clearing_reuses_both_arrays_and_resets_every_cell() {
        let mut buffer = Framebuffer::new(Viewport::new(3, 2).unwrap()).unwrap();
        let glyphs = (buffer.glyphs.as_ptr(), buffer.glyphs.capacity());
        let depths = (buffer.depths.as_ptr(), buffer.depths.capacity());
        for background in [Glyph::new(b'.').unwrap(), Glyph::SPACE] {
            buffer
                .depths
                .copy_from_slice(&[0.0, 0.2, 0.4, 0.6, 0.8, 1.0]);
            buffer.clear(background);
            assert_eq!(buffer.frame().glyphs(), &[background; 6]);
            assert_eq!(buffer.depths, [f32::INFINITY; 6]);
            assert_eq!((buffer.glyphs.as_ptr(), buffer.glyphs.capacity()), glyphs);
            assert_eq!((buffer.depths.as_ptr(), buffer.depths.capacity()), depths);
        }
    }

    #[test]
    fn cell_count_and_depth_byte_overflow_are_rejected_before_allocation() {
        let too_many_depths = isize::MAX as usize / size_of::<f32>() + 1;
        for (width, height) in [(usize::MAX, 2), (too_many_depths, 1)] {
            let viewport = Viewport::new(width, height).unwrap();
            assert_eq!(
                Framebuffer::new(viewport).err(),
                Some(FramebufferError::SizeOverflow)
            );
        }
    }
}
