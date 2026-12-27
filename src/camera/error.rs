use std::fmt;

/// A camera parameter or matrix that cannot define a valid camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraError {
    /// A position or direction contains NaN or infinity.
    NonFiniteInput,
    /// The eye and target are the same point.
    CoincidentEyeAndTarget,
    /// The up direction has zero length.
    InvalidUpDirection,
    /// The up direction is too close to the viewing axis.
    ParallelUpDirection,
    /// A required matrix coefficient is outside the usable range of `f32`.
    UnrepresentableMatrix,
}

impl fmt::Display for CameraError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NonFiniteInput => "camera positions and directions must be finite",
            Self::CoincidentEyeAndTarget => "the eye and target must be distinct",
            Self::InvalidUpDirection => "the up direction must be nonzero",
            Self::ParallelUpDirection => "the up direction is too close to the viewing axis",
            Self::UnrepresentableMatrix => "the camera matrix cannot be represented in f32",
        })
    }
}

impl std::error::Error for CameraError {}
