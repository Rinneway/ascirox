use std::fmt;

/// A light parameter outside its supported range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightingError {
    /// The direction is zero or has a non-finite component.
    InvalidDirection,
    /// The ambient brightness is outside `[0, 1]` or non-finite.
    InvalidAmbient,
}

impl fmt::Display for LightingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidDirection => "light direction must be finite and nonzero",
            Self::InvalidAmbient => "ambient brightness must be finite and in [0, 1]",
        })
    }
}

impl std::error::Error for LightingError {}
