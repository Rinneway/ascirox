//! World-space lighting for surfaces with unit normals.
//!
//! A light returns a brightness in `[0, 1]`. The caller decides how to
//! represent that brightness in a frame.

mod directional;
mod error;

pub use directional::DirectionalLight;
pub use error::LightingError;
