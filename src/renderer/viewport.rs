use super::ViewportError;

/// A rectangular grid of terminal cells with a fixed physical aspect ratio.
///
/// Pass [Self::aspect_ratio] to [Perspective::new](crate::camera::Perspective::new).
/// Create a new viewport and projection when the grid or font dimensions change.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    width: usize,
    height: usize,
    cell_aspect: f32,
    aspect_ratio: f32,
}

impl Viewport {
    /// Creates a grid with cells half as wide as they are tall.
    /// Both dimensions must be nonzero.
    pub fn new(width: usize, height: usize) -> Result<Self, ViewportError> {
        Self::with_cell_aspect(width, height, 0.5)
    }

    /// Uses the physical width of one cell divided by its height.
    /// A square cell has an aspect of `1.0`.
    ///
    /// Rejects zero dimensions and nonpositive or non-finite cell aspects.
    /// The resulting grid aspect ratio must also fit in a positive finite `f32`.
    pub fn with_cell_aspect(
        width: usize,
        height: usize,
        cell_aspect: f32,
    ) -> Result<Self, ViewportError> {
        if width == 0 {
            return Err(ViewportError::ZeroWidth);
        }
        if height == 0 {
            return Err(ViewportError::ZeroHeight);
        }
        if !cell_aspect.is_finite() || cell_aspect <= 0.0 {
            return Err(ViewportError::InvalidCellAspect);
        }

        // The intermediate physical width can overflow f32 even when the ratio fits.
        let aspect_ratio = (width as f64 * f64::from(cell_aspect) / height as f64) as f32;
        if !aspect_ratio.is_finite() || aspect_ratio == 0.0 {
            return Err(ViewportError::UnrepresentableAspectRatio);
        }
        Ok(Self {
            width,
            height,
            cell_aspect,
            aspect_ratio,
        })
    }

    /// Number of columns.
    pub const fn width(&self) -> usize {
        self.width
    }

    /// Number of rows.
    pub const fn height(&self) -> usize {
        self.height
    }

    /// Physical width of one cell divided by its height.
    pub const fn cell_aspect(&self) -> f32 {
        self.cell_aspect
    }

    /// Cached physical width-to-height ratio of the entire grid.
    pub const fn aspect_ratio(&self) -> f32 {
        self.aspect_ratio
    }
}
