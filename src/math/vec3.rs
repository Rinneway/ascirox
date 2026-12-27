use std::ops::{Add, Div, Mul, Neg, Sub};

/// A three-dimensional vector with single-precision components.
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

    /// Returns the Euclidean length without squaring large components directly.
    pub fn length(self) -> f32 {
        self.x.hypot(self.y).hypot(self.z)
    }

    /// Returns the squared length. The square can overflow or underflow
    /// even when the length itself is representable.
    pub fn length_squared(self) -> f32 {
        self.dot(self)
    }

    /// Returns the scalar product of the two vectors.
    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    /// Returns the right-handed cross product. For example, X cross Y is Z.
    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    /// Returns a unit vector in the same direction, or `None` if the vector
    /// is zero or any component is infinite or NaN.
    pub fn try_normalize(self) -> Option<Self> {
        if !self.x.is_finite() || !self.y.is_finite() || !self.z.is_finite() {
            return None;
        }

        let scale = self.x.abs().max(self.y.abs()).max(self.z.abs());
        if scale == 0.0 {
            return None;
        }

        // Scaling puts the squared length in [1, 3], even for extreme inputs.
        let scaled = self / scale;
        Some(scaled / scaled.length_squared().sqrt())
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
