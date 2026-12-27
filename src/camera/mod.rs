//! Right-handed cameras looking along negative Z in view space.

mod error;
mod perspective;
mod view;

use crate::math::Projection;

pub use error::CameraError;
pub use perspective::Perspective;
pub use view::View;

/// Supplies a transform from view space to homogeneous clip space.
pub trait CameraProjection {
    /// Returns the projection for this model. The visible depth range is
    /// `0 <= z <= w` before perspective division.
    fn projection(&self) -> Projection;
}
