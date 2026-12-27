use std::ops::{Add, Div, Mul, Neg, Sub};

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

    fn to_f64_array(self) -> [f64; 3] {
        [self.x, self.y, self.z].map(f64::from)
    }

    fn length_squared_f64([x, y, z]: [f64; 3]) -> f64 {
        x * x + y * y + z * z
    }

    /// Returns the Euclidean length.
    pub fn length(self) -> f32 {
        Self::length_squared_f64(self.to_f64_array()).sqrt() as f32
    }

    /// Returns the squared length. The square can overflow or underflow
    /// even when the length itself is representable.
    pub fn length_squared(self) -> f32 {
        Self::length_squared_f64(self.to_f64_array()) as f32
    }

    /// Returns the scalar product of the two vectors.
    pub fn dot(self, other: Self) -> f32 {
        let [ax, ay, az] = self.to_f64_array();
        let [bx, by, bz] = other.to_f64_array();
        let (x, y, z) = (ax * bx, ay * by, az * bz);

        // Add the smallest term last so it survives cancellation of the other two.
        let sum = if x.abs() <= y.abs() && x.abs() <= z.abs() {
            (y + z) + x
        } else if y.abs() <= z.abs() {
            (x + z) + y
        } else {
            (x + y) + z
        };
        sum as f32
    }

    fn cross_f64(self, other: Self) -> [f64; 3] {
        let [ax, ay, az] = self.to_f64_array();
        let [bx, by, bz] = other.to_f64_array();
        [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx]
    }

    /// Returns the right-handed cross product. For example, X cross Y is Z.
    pub fn cross(self, other: Self) -> Self {
        let [x, y, z] = self.cross_f64(other);
        Self::new(x as f32, y as f32, z as f32)
    }

    pub(super) fn try_unit_cross(self, other: Self) -> Option<Self> {
        // The cross product can exceed the f32 range even when its unit vector fits.
        Self::normalize_f64(self.cross_f64(other))
    }

    /// Returns a unit vector in the same direction, or `None` if the vector
    /// is zero or any component is infinite or NaN.
    pub fn try_normalize(self) -> Option<Self> {
        Self::normalize_f64(self.to_f64_array())
    }

    fn normalize_f64(components: [f64; 3]) -> Option<Self> {
        let length = Self::length_squared_f64(components).sqrt();
        if length == 0.0 || !length.is_finite() {
            return None;
        }

        let [x, y, z] = components.map(|v| (v / length) as f32);
        Some(Self::new(x, y, z))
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
