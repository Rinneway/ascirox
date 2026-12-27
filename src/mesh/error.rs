use std::fmt;

/// An error in the indices or positions of a triangle mesh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshError {
    /// Two or more corners refer to the same position index.
    RepeatedIndex {
        /// The index used more than once.
        index: u32,
    },
    /// A position contains NaN or infinity.
    NonFinitePosition {
        /// The zero-based position in the vertex buffer.
        position: usize,
    },
    /// A corner refers to a position outside the buffer.
    IndexOutOfBounds {
        /// The zero-based triangle number.
        triangle: usize,
        /// The invalid position index.
        index: u32,
        /// The number of available positions.
        position_count: usize,
    },
    /// The three positions coincide or lie on a single line.
    DegenerateTriangle {
        /// The zero-based triangle number.
        triangle: usize,
    },
}

impl fmt::Display for MeshError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RepeatedIndex { index } => write!(f, "triangle repeats position index {index}"),
            Self::NonFinitePosition { position } => write!(f, "position {position} is not finite"),
            Self::IndexOutOfBounds {
                triangle,
                index,
                position_count,
            } => write!(
                f,
                "triangle {triangle} refers to index {index} in a buffer of {position_count} positions"
            ),
            Self::DegenerateTriangle { triangle } => write!(f, "triangle {triangle} has zero area"),
        }
    }
}

impl std::error::Error for MeshError {}
