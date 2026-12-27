//! Cartesian geometry and homogeneous coordinates.
//!
//! Components and public results use `f32`. Calculations that combine products
//! use `f64` intermediates to limit rounding and overflow.

mod geometry;
mod vec3;
mod vec4;

pub use geometry::{Direction3, Normal3, Point3};
pub use vec3::Vec3;
pub use vec4::{ClipPosition, Vec4};
