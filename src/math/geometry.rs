use std::marker::PhantomData;
use std::ops::{Add, Mul, Sub};

use super::{CartesianSpace, Vec3, wide};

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
///
/// Points must share a frame of reference before subtraction.
///
/// ```compile_fail
/// use ascirox::math::{Point, Point3, WorldSpace};
/// let local = Point3::new(1.0, 0.0, 0.0);
/// let world = Point::<WorldSpace>::new(1.0, 0.0, 0.0);
/// let _ = world - local;
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point<S: CartesianSpace>(Vec3, PhantomData<S>);

impl<S: CartesianSpace> Point<S> {
    /// Creates a point at the given coordinates.
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self(Vec3::new(x, y, z), PhantomData)
    }

    /// Returns the coordinates relative to the origin.
    pub const fn to_vec3(self) -> Vec3 {
        self.0
    }
}

impl<S: CartesianSpace> Sub for Point<S> {
    type Output = Direction<S>;

    fn sub(self, rhs: Self) -> Direction<S> {
        Direction(self.0 - rhs.0, PhantomData)
    }
}

impl<S: CartesianSpace> Add<Direction<S>> for Point<S> {
    type Output = Self;

    fn add(self, rhs: Direction<S>) -> Self {
        Self(self.0 + rhs.0, PhantomData)
    }
}

impl<S: CartesianSpace> Sub<Direction<S>> for Point<S> {
    type Output = Self;

    fn sub(self, rhs: Direction<S>) -> Self {
        Self(self.0 - rhs.0, PhantomData)
    }
}

/// A displacement with arbitrary magnitude, including zero.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Direction<S: CartesianSpace>(Vec3, PhantomData<S>);

impl<S: CartesianSpace> Direction<S> {
    /// Creates a displacement without normalizing it.
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self(Vec3::new(x, y, z), PhantomData)
    }

    /// Returns the displacement components.
    pub const fn to_vec3(self) -> Vec3 {
        self.0
    }
}

impl<S: CartesianSpace> Add for Direction<S> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0, PhantomData)
    }
}

impl<S: CartesianSpace> Sub for Direction<S> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0, PhantomData)
    }
}

impl<S: CartesianSpace> Mul<f32> for Direction<S> {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self {
        Self(self.0 * rhs, PhantomData)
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
pub struct Normal<S: CartesianSpace>(Vec3, PhantomData<S>);

impl<S: CartesianSpace> Normal<S> {
    /// Computes the right-handed unit normal of two edges with a common origin.
    /// Returns `None` for zero, parallel or non-finite edges.
    pub fn try_from_edges(a: Direction<S>, b: Direction<S>) -> Option<Self> {
        a.0.try_unit_cross(b.0)
            .map(|normal| Self(normal, PhantomData))
    }

    pub(super) fn try_from_area(area: [f64; 3]) -> Option<Self> {
        // A transformed area contains products of four f32 values. Its
        // components fit in f64, but their squares can overflow or underflow.
        let [x, y, z] = area.map(f64::abs);
        let scale = x.max(y).max(z);
        if scale == 0.0 {
            return None;
        }
        let unit = wide::try_normalize(area.map(|v| v / scale))?;
        Some(Self(Vec3::from_f64_array(unit), PhantomData))
    }

    /// Returns the unit vector perpendicular to the surface.
    pub const fn to_vec3(self) -> Vec3 {
        self.0
    }
}
