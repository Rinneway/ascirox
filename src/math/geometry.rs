use std::ops::{Add, Mul, Sub};

use super::Vec3;

/// A Cartesian position. Subtract two points to get a displacement.
///
/// Two positions cannot be added directly.
///
/// ```compile_fail
/// use ascirox::math::Point3;
/// let a = Point3::new(1.0, 0.0, 0.0);
/// let b = Point3::new(3.0, 0.0, 0.0);
/// let _ = a + b;
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point3(Vec3);

impl Point3 {
    /// Creates a point at the given coordinates.
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self(Vec3::new(x, y, z))
    }

    /// Returns the coordinates relative to the origin.
    pub const fn to_vec3(self) -> Vec3 {
        self.0
    }
}

impl Sub for Point3 {
    type Output = Direction3;

    fn sub(self, rhs: Self) -> Direction3 {
        Direction3(self.0 - rhs.0)
    }
}

impl Add<Direction3> for Point3 {
    type Output = Self;

    fn add(self, rhs: Direction3) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl Sub<Direction3> for Point3 {
    type Output = Self;

    fn sub(self, rhs: Direction3) -> Self {
        Self(self.0 - rhs.0)
    }
}

/// A displacement with arbitrary magnitude, including zero.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Direction3(Vec3);

impl Direction3 {
    /// Creates a displacement without normalizing it.
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self(Vec3::new(x, y, z))
    }

    /// Returns the displacement components.
    pub const fn to_vec3(self) -> Vec3 {
        self.0
    }
}

impl Add for Direction3 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl Sub for Direction3 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0)
    }
}

impl Mul<f32> for Direction3 {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self {
        Self(self.0 * rhs)
    }
}

/// A unit surface normal. Reversing the edge order reverses the normal.
///
/// A normal cannot be used as a displacement.
///
/// ```compile_fail
/// use ascirox::math::{Normal3, Point3};
/// fn translate(p: Point3, n: Normal3) -> Point3 {
///     p + n
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Normal3(Vec3);

impl Normal3 {
    /// Computes the right-handed unit normal of two edges with a common origin.
    /// Returns `None` for zero, parallel or non-finite edges.
    pub fn try_from_edges(a: Direction3, b: Direction3) -> Option<Self> {
        a.0.try_unit_cross(b.0).map(Self)
    }

    /// Returns the unit vector perpendicular to the surface.
    pub const fn to_vec3(self) -> Vec3 {
        self.0
    }
}
