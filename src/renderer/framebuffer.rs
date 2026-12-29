use std::alloc::Layout;

use super::{Glyph, RenderError, Viewport};

#[cfg(test)]
mod tests;

// Framebuffer::new checks that width * height fits before any cell is accessed.
fn cell_index(viewport: &Viewport, x: usize, y: usize) -> Option<usize> {
    (x < viewport.width() && y < viewport.height()).then(|| y * viewport.width() + x)
}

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
        let index = cell_index(&self.viewport, x, y)?;
        Some(self.glyphs[index])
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

/// Both arrays use the same row-major index for a cell.
pub(super) struct Framebuffer {
    viewport: Viewport,
    glyphs: Vec<Glyph>,
    depths: Vec<f32>,
}

impl Framebuffer {
    pub(super) fn new(viewport: Viewport) -> Result<Self, RenderError> {
        let len = viewport
            .width()
            .checked_mul(viewport.height())
            .ok_or(RenderError::SizeOverflow)?;
        // Depths are the larger array. Check its byte size before allocating either.
        Layout::array::<f32>(len).map_err(|_| RenderError::SizeOverflow)?;

        let mut glyphs = Vec::new();
        let mut depths = Vec::new();
        glyphs
            .try_reserve_exact(len)
            .map_err(|_| RenderError::AllocationFailed)?;
        depths
            .try_reserve_exact(len)
            .map_err(|_| RenderError::AllocationFailed)?;
        glyphs.resize(len, Glyph::SPACE);
        depths.resize(len, f32::INFINITY);
        Ok(Self {
            viewport,
            glyphs,
            depths,
        })
    }

    pub(super) const fn viewport(&self) -> Viewport {
        self.viewport
    }

    pub(super) fn clear(&mut self, background: Glyph) {
        self.glyphs.fill(background);
        self.depths.fill(f32::INFINITY);
    }

    /// Returns true if the fragment replaces both the glyph and depth.
    /// Depth must be in `[0, 1]`. The first fragment wins ties, even for spaces.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "The drawing pass will call the rasterizers")
    )]
    pub(super) fn write_fragment(&mut self, x: usize, y: usize, depth: f32, glyph: Glyph) -> bool {
        let Some(index) = cell_index(&self.viewport, x, y) else {
            return false;
        };
        if (0.0..=1.0).contains(&depth) && depth < self.depths[index] {
            self.depths[index] = depth;
            self.glyphs[index] = glyph;
            true
        } else {
            false
        }
    }

    pub(super) fn frame(&self) -> Frame<'_> {
        Frame {
            viewport: self.viewport,
            glyphs: &self.glyphs,
        }
    }
}
