//! Cartesian geometry and homogeneous coordinates.
//!
//! Components and public results use `f32`. Calculations that combine products
//! use `f64` intermediates to limit rounding and overflow.

mod geometry;
mod mat4;
mod quaternion;
mod space;
mod transform;
mod vec3;
mod vec4;
pub(crate) mod wide;

pub use geometry::{Direction, Normal, Point};
pub use mat4::Mat4;
pub use quaternion::UnitQuat;
pub use space::{CartesianSpace, ClipSpace, LocalSpace, ViewSpace, WorldSpace};
pub use transform::{Projection, Transform};
pub use vec3::Vec3;
pub use vec4::{ClipPosition, Vec4};

/// A point in model-local coordinates.
pub type Point3 = Point<LocalSpace>;
/// A displacement in model-local coordinates.
pub type Direction3 = Direction<LocalSpace>;
/// A unit normal in model-local coordinates.
pub type Normal3 = Normal<LocalSpace>;
