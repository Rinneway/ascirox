use std::ops::{Add, Mul, Sub};

use super::{CartesianSpace, Direction, Point};

/// Four raw components. Arithmetic acts on all four, including `w`.
/// Equality compares components, so proportional vectors can compare unequal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec4 {
    /// The x component.
    pub x: f32,
    /// The y component.
    pub y: f32,
    /// The z component.
    pub z: f32,
    /// The homogeneous component.
    pub w: f32,
}

impl Vec4 {
    /// Creates a vector with the supplied homogeneous component.
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }

    /// Encodes a Cartesian point with `w = 1`.
    ///
    /// ```compile_fail
    /// use ascirox::math::{Direction3, Vec4};
    /// let _ = Vec4::point(Direction3::new(1.0, 0.0, 0.0));
    /// ```
    pub const fn point<S: CartesianSpace>(point: Point<S>) -> Self {
        let p = point.to_vec3();
        Self::new(p.x, p.y, p.z, 1.0)
    }

    /// Encodes a displacement with `w = 0` so translation leaves it unchanged.
    ///
    /// ```compile_fail
    /// use ascirox::math::{Point3, Vec4};
    /// let _ = Vec4::direction(Point3::new(1.0, 0.0, 0.0));
    /// ```
    pub const fn direction<S: CartesianSpace>(direction: Direction<S>) -> Self {
        let d = direction.to_vec3();
        Self::new(d.x, d.y, d.z, 0.0)
    }
}

impl Add for Vec4 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(
            self.x + rhs.x,
            self.y + rhs.y,
            self.z + rhs.z,
            self.w + rhs.w,
        )
    }
}

impl Sub for Vec4 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::new(
            self.x - rhs.x,
            self.y - rhs.y,
            self.z - rhs.z,
            self.w - rhs.w,
        )
    }
}

impl Mul<f32> for Vec4 {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs, self.w * rhs)
    }
}

/// A position in clip space before clipping and perspective division.
///
/// ```compile_fail
/// use ascirox::math::{ClipPosition, Vec4};
/// fn clip_vertex(_: ClipPosition) {}
/// clip_vertex(Vec4::new(0.0, 0.0, 0.5, 1.0));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClipPosition(Vec4);

impl ClipPosition {
    /// Marks projected coordinates as a clip position, preserving any sign of `w`.
    pub const fn new(coordinates: Vec4) -> Self {
        Self(coordinates)
    }

    /// Returns the original coordinates without dividing by `w`.
    pub const fn to_vec4(self) -> Vec4 {
        self.0
    }
}
