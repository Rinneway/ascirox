/// Marks a Cartesian coordinate system in which points and displacements exist.
pub trait CartesianSpace: Copy {}

/// Coordinates relative to a model's origin and axes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalSpace {}

/// Coordinates shared by objects in the scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldSpace {}

/// Camera-relative coordinates, with the camera looking along negative Z.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewSpace {}

/// Homogeneous coordinates before clipping. Use [super::ClipPosition] here.
///
/// ```compile_fail
/// use ascirox::math::{ClipSpace, Point};
/// let _ = Point::<ClipSpace>::new(1.0, 2.0, 3.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipSpace {}

impl CartesianSpace for LocalSpace {}
impl CartesianSpace for WorldSpace {}
impl CartesianSpace for ViewSpace {}
