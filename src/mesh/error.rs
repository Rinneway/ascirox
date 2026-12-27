use std::fmt;

/// An error in the indices or positions of a triangle mesh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshError {
    /// Two or more corners refer to the same position index.
    RepeatedIndex {
        /// The index used more than once.
        index: u32,
    },
}

impl fmt::Display for MeshError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RepeatedIndex { index } => write!(f, "triangle repeats position index {index}"),
        }
    }
}

impl std::error::Error for MeshError {}
