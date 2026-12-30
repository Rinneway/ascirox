use std::marker::PhantomData;
use std::ops::Mul;

use super::{
    CartesianSpace, ClipPosition, ClipSpace, Direction, Mat4, Normal, Point, UnitQuat, Vec3, Vec4,
    ViewSpace, wide,
};

/// A matrix whose input and output coordinate systems are checked at compile time.
///
/// In `b * a`, the destination of `a` must match the source of `b`.
///
/// ```compile_fail
/// use ascirox::math::{LocalSpace, Transform, ViewSpace, WorldSpace};
/// fn wrong_order(model: Transform<LocalSpace, WorldSpace>, view: Transform<WorldSpace, ViewSpace>) {
///     let _ = model * view;
/// }
/// ```
///
/// Applying the model matrix a second time would treat a world point as local.
///
/// ```compile_fail
/// use ascirox::math::{LocalSpace, Point3, Transform, WorldSpace};
/// fn twice(model: Transform<LocalSpace, WorldSpace>, point: Point3) {
///     let _ = model * (model * point);
/// }
/// ```
///
/// A normal requires the inverse transpose of the linear part.
///
/// ```compile_fail
/// use ascirox::math::{LocalSpace, Normal3, Transform, WorldSpace};
/// fn wrong_normal(model: Transform<LocalSpace, WorldSpace>, normal: Normal3) {
///     let _ = model * normal;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform<From: CartesianSpace, To> {
    matrix: Mat4,
    spaces: PhantomData<fn(From) -> To>,
}

impl<From: CartesianSpace, To> Transform<From, To> {
    const fn new(matrix: Mat4) -> Self {
        Self {
            matrix,
            spaces: PhantomData,
        }
    }

    /// Extracts the raw matrix, discarding the space tags.
    pub const fn to_mat4(self) -> Mat4 {
        self.matrix
    }
}

impl<S: CartesianSpace> Transform<S, S> {
    /// Preserves both the coordinates and their space.
    pub const IDENTITY: Self = Self::new(Mat4::IDENTITY);
}

impl<From: CartesianSpace, To: CartesianSpace> Transform<From, To> {
    /// Translates by a finite displacement in the destination space.
    ///
    /// ```compile_fail
    /// use ascirox::math::{Direction3, LocalSpace, Transform, WorldSpace};
    /// let local = Direction3::new(1.0, 0.0, 0.0);
    /// let _ = Transform::<LocalSpace, WorldSpace>::translation(local);
    /// ```
    pub fn translation(offset: Direction<To>) -> Option<Self> {
        Self::from_trs(offset, UnitQuat::IDENTITY, Vec3::ONE)
    }

    /// Scales along the source axes. Zero collapses an axis and a negative
    /// factor reflects it. Returns `None` for non-finite factors.
    pub fn scale(factors: Vec3) -> Option<Self> {
        Self::from_trs(Direction::new(0.0, 0.0, 0.0), UnitQuat::IDENTITY, factors)
    }

    /// Applies a single finite scale factor to all three axes.
    pub fn uniform_scale(factor: f32) -> Option<Self> {
        Self::scale(Vec3::new(factor, factor, factor))
    }

    /// Rotates about the origin without translating or scaling.
    pub fn rotation(orientation: UnitQuat) -> Self {
        Self::new(orientation.to_mat4())
    }

    /// Builds `T * R * S`. Scales along the source axes, rotates about the
    /// origin, then translates in destination coordinates. Returns `None`
    /// for a non-finite offset or scale. Zero scale is valid but singular.
    /// Rotation and scaling share one final rounding to `f32` per entry.
    pub fn from_trs(offset: Direction<To>, orientation: UnitQuat, factors: Vec3) -> Option<Self> {
        // Right-multiplying R by a diagonal scale scales each basis column.
        // Left-multiplying by T replaces the fourth column with the new origin.
        let [x, y, z] = orientation.scaled_axes(factors);
        let t = offset.to_vec3();
        Self::try_from_affine(Mat4::from_cols([x, y, z, Vec4::new(t.x, t.y, t.z, 1.0)]))
    }

    /// Accepts finite affine matrices with last row exactly `[0, 0, 0, 1]`.
    /// The caller identifies the source and destination coordinate systems.
    pub fn try_from_affine(matrix: Mat4) -> Option<Self> {
        let last_row = matrix.to_cols().map(|column| column.w);
        (matrix.is_finite() && last_row == [0.0, 0.0, 0.0, 1.0]).then_some(Self::new(matrix))
    }

    /// Inverts the matrix and swaps the source and destination spaces.
    pub fn try_inverse(self) -> Option<Transform<To, From>> {
        Transform::try_from_affine(self.matrix.try_inverse()?)
    }

    // For the linear part A, (A u) x (A v) = cofactor(A) (u x v).
    // Prepare its columns once per mesh. This preserves winding under
    // reflections and works even when the transform has no inverse.
    pub(crate) fn face_normals(self) -> impl Fn([Point<From>; 3]) -> Option<Normal<To>> {
        let [x, y, z, _] = self
            .matrix
            .to_cols()
            .map(|v| [v.x, v.y, v.z].map(f64::from));
        let nx = wide::cross(y, z);
        let ny = wide::cross(z, x);
        let nz = wide::cross(x, y);
        move |points| {
            let [a, b, c] = wide::triangle_area_terms(points.map(Point::to_vec3)).map(wide::sum);
            let area = std::array::from_fn(|i| wide::sum([a * nx[i], b * ny[i], c * nz[i]]));
            Normal::try_from_area(area)
        }
    }
}

impl<From: CartesianSpace, To: CartesianSpace> Mul<Point<From>> for Transform<From, To> {
    type Output = Point<To>;

    fn mul(self, point: Point<From>) -> Self::Output {
        let p = self.matrix * Vec4::point(point);
        Point::new(p.x, p.y, p.z)
    }
}

impl<From: CartesianSpace, To: CartesianSpace> Mul<Direction<From>> for Transform<From, To> {
    type Output = Direction<To>;

    fn mul(self, direction: Direction<From>) -> Self::Output {
        let d = self.matrix * Vec4::direction(direction);
        Direction::new(d.x, d.y, d.z)
    }
}

impl<A: CartesianSpace, B: CartesianSpace, C> Mul<Transform<A, B>> for Transform<B, C> {
    type Output = Transform<A, C>;

    fn mul(self, rhs: Transform<A, B>) -> Self::Output {
        Transform::new(self.matrix * rhs.matrix)
    }
}

/// A projection takes view-space points into clip space.
///
/// ```compile_fail
/// use ascirox::math::{Point, Projection, WorldSpace};
/// fn skip_view(projection: Projection, point: Point<WorldSpace>) {
///     let _ = projection * point;
/// }
/// ```
///
/// ```compile_fail
/// use ascirox::math::{Direction, Projection, ViewSpace};
/// fn project_direction(projection: Projection, direction: Direction<ViewSpace>) {
///     let _ = projection * direction;
/// }
/// ```
pub type Projection = Transform<ViewSpace, ClipSpace>;

impl Projection {
    /// Tags a finite view-to-clip matrix. Camera parameters are the caller's responsibility.
    pub fn try_from_mat4(matrix: Mat4) -> Option<Self> {
        matrix.is_finite().then_some(Self::new(matrix))
    }

    // Apply translation before the perspective depth offset. Baking both into
    // one f32 coefficient can move a point outside the near or far plane.
    pub(crate) fn project_after<S: CartesianSpace>(
        self,
        view: Transform<S, ViewSpace>,
        combined: Transform<S, ClipSpace>,
        point: Point<S>,
    ) -> ClipPosition {
        let relative = view * point;
        if relative.to_vec3().is_finite() {
            self * relative
        } else {
            // A contracting projection can keep the final coordinates finite
            // even when an intermediate view-space coordinate overflows.
            combined * point
        }
    }
}

impl<From: CartesianSpace> Mul<Point<From>> for Transform<From, ClipSpace> {
    type Output = ClipPosition;

    fn mul(self, point: Point<From>) -> ClipPosition {
        ClipPosition::new(self.matrix * Vec4::point(point))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::{LocalSpace, Point3, WorldSpace};

    #[test]
    fn transformed_areas_are_normalized_even_when_their_squares_do_not_fit() {
        for size in [f32::from_bits(1), f32::MAX] {
            let model = Transform::<LocalSpace, WorldSpace>::uniform_scale(size).unwrap();
            let normal = model.face_normals();
            let a = Point3::new(-size, -size, 0.0);
            let b = Point3::new(size, -size, 0.0);
            let c = Point3::new(0.0, size, 0.0);
            assert_eq!(normal([a, b, c]).unwrap().to_vec3(), Vec3::Z);
            assert_eq!(normal([a, c, b]).unwrap().to_vec3(), -Vec3::Z);
        }
    }

    #[test]
    fn a_tiny_offset_keeps_its_orientation_in_every_cyclic_order() {
        let large = 2.0_f32.powi(100);
        let a = Point3::new(large, large, 0.0);
        let b = Point3::new(-large, -large, 0.0);
        let c = Point3::new(0.0, 2.0_f32.powi(-100), 0.0);
        let normal = Transform::<LocalSpace, LocalSpace>::IDENTITY.face_normals();
        for points in [[a, b, c], [b, c, a], [c, a, b]] {
            assert_eq!(normal(points).unwrap().to_vec3(), -Vec3::Z);
        }
    }
}
