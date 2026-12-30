use std::ops::{Add, Div, Mul, Neg, Sub};

use super::wide;

/// A three-dimensional vector with single-precision components.
///
/// Lengths, normalization, and dot and cross products use `f64` intermediates.
/// The final result must still fit in `f32`.
///
/// Equality compares each component exactly. Use a tolerance when comparing
/// the results of floating-point calculations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    /// The x component.
    pub x: f32,
    /// The y component.
    pub y: f32,
    /// The z component.
    pub z: f32,
}

impl Vec3 {
    /// The zero vector.
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    /// A vector with all three components set to one.
    pub const ONE: Self = Self::new(1.0, 1.0, 1.0);
    /// The unit vector along the positive x-axis.
    pub const X: Self = Self::new(1.0, 0.0, 0.0);
    /// The unit vector along the positive y-axis.
    pub const Y: Self = Self::new(0.0, 1.0, 0.0);
    /// The unit vector along the positive z-axis.
    pub const Z: Self = Self::new(0.0, 0.0, 1.0);

    /// Creates a vector from its Cartesian components.
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub(crate) fn to_f64_array(self) -> [f64; 3] {
        [self.x, self.y, self.z].map(f64::from)
    }

    pub(crate) fn from_f64_array([x, y, z]: [f64; 3]) -> Self {
        Self::new(x as f32, y as f32, z as f32)
    }

    pub(crate) fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    /// Returns the Euclidean length.
    pub fn length(self) -> f32 {
        wide::length_squared(self.to_f64_array()).sqrt() as f32
    }

    /// Returns the squared length. The square can overflow or underflow
    /// even when the length itself is representable.
    pub fn length_squared(self) -> f32 {
        wide::length_squared(self.to_f64_array()) as f32
    }

    /// Returns the scalar product of the two vectors.
    pub fn dot(self, other: Self) -> f32 {
        self.dot_f64(other) as f32
    }

    pub(crate) fn dot_f64(self, other: Self) -> f64 {
        let [ax, ay, az] = self.to_f64_array();
        let [bx, by, bz] = other.to_f64_array();
        let (x, y, z) = (ax * bx, ay * by, az * bz);

        // Add the smallest term last so it survives cancellation of the other two.
        if x.abs() <= y.abs() && x.abs() <= z.abs() {
            (y + z) + x
        } else if y.abs() <= z.abs() {
            (x + z) + y
        } else {
            (x + y) + z
        }
    }

    /// Returns the right-handed cross product. For example, X cross Y is Z.
    pub fn cross(self, other: Self) -> Self {
        Self::from_f64_array(wide::cross(self.to_f64_array(), other.to_f64_array()))
    }

    pub(super) fn try_unit_cross(self, other: Self) -> Option<Self> {
        // The cross product can exceed the f32 range even when its unit vector fits.
        wide::try_normalize(wide::cross(self.to_f64_array(), other.to_f64_array()))
            .map(Self::from_f64_array)
    }

    /// Returns a unit vector in the same direction, or `None` if the vector
    /// is zero or any component is infinite or NaN.
    pub fn try_normalize(self) -> Option<Self> {
        wide::try_normalize(self.to_f64_array()).map(Self::from_f64_array)
    }
}

impl Add for Vec3 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl Sub for Vec3 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl Mul<f32> for Vec3 {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}

impl Div<f32> for Vec3 {
    type Output = Self;

    fn div(self, rhs: f32) -> Self {
        Self::new(self.x / rhs, self.y / rhs, self.z / rhs)
    }
}

impl Neg for Vec3 {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}
