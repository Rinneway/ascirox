use std::fmt;

/// An invalid viewport dimension or aspect ratio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewportError {
    /// The grid has no columns.
    ZeroWidth,
    /// The grid has no rows.
    ZeroHeight,
    /// The cell width-to-height ratio is nonpositive or non-finite.
    InvalidCellAspect,
    /// The physical grid aspect ratio rounds to zero or overflows `f32`.
    UnrepresentableAspectRatio,
}

impl fmt::Display for ViewportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ZeroWidth => "viewport width must be nonzero",
            Self::ZeroHeight => "viewport height must be nonzero",
            Self::InvalidCellAspect => "cell aspect must be positive and finite",
            Self::UnrepresentableAspectRatio => "viewport aspect ratio is outside the f32 range",
        })
    }
}

impl std::error::Error for ViewportError {}
