use std::fmt;

/// A byte or character outside the printable ASCII range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlyphError;

impl fmt::Display for GlyphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("glyph must be a printable ASCII character (0x20 through 0x7E)")
    }
}

impl std::error::Error for GlyphError {}

/// An invalid sequence of printable ASCII shades.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlyphRampError {
    /// There is no glyph to sample.
    Empty,
    /// The input contains a character outside the printable ASCII range.
    InvalidGlyph {
        /// Zero-based byte offset of the first invalid character.
        index: usize,
    },
}

impl fmt::Display for GlyphRampError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("a glyph ramp needs at least one glyph"),
            Self::InvalidGlyph { index } => {
                write!(
                    f,
                    "expected printable ASCII at byte {index} of the glyph ramp"
                )
            }
        }
    }
}

impl std::error::Error for GlyphRampError {}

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

/// A failure while creating, resizing or drawing into a renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderError {
    /// A frame or projected vertex buffer exceeds the platform's size limit.
    SizeOverflow,
    /// The allocator could not reserve space for a buffer.
    AllocationFailed,
    /// The combined model, view and projection matrix contains NaN or infinity.
    NonFiniteTransform,
    /// A referenced position produced a non-finite clip coordinate.
    NonFiniteVertex {
        /// Zero-based index in the mesh's position buffer.
        vertex: usize,
    },
    /// The clipper could not produce a valid polygon.
    ClippingFailed {
        /// Zero-based index in the mesh's triangle buffer.
        triangle: usize,
    },
    /// A clipped position could not be converted to normalized coordinates.
    InvalidProjection {
        /// Zero-based index in the mesh's triangle buffer.
        triangle: usize,
    },
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SizeOverflow => f.write_str("render buffer size exceeds the platform limit"),
            Self::AllocationFailed => f.write_str("could not allocate a render buffer"),
            Self::NonFiniteTransform => f.write_str("combined transform is not finite"),
            Self::NonFiniteVertex { vertex } => {
                write!(f, "projected vertex {vertex} is not finite")
            }
            Self::ClippingFailed { triangle } => write!(f, "could not clip triangle {triangle}"),
            Self::InvalidProjection { triangle } => {
                write!(f, "could not normalize clipped triangle {triangle}")
            }
        }
    }
}

impl std::error::Error for RenderError {}
