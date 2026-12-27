use crate::math::{
    Direction, Mat4, Point, Transform, UnitQuat, Vec3, Vec4, ViewSpace, WorldSpace, wide,
};

use super::CameraError;

/// A transform from world coordinates to camera-relative coordinates.
pub type View = Transform<WorldSpace, ViewSpace>;

impl View {
    /// Places the eye at the origin and the target on the negative Z axis.
    /// The up hint determines the roll and need not be a unit vector.
    ///
    /// Rejects non-finite inputs, coincident points, zero up and a translation
    /// that overflows `f32`. To avoid unstable roll, the sine of the angle
    /// between the up hint and the viewing axis must exceed `f32::EPSILON`.
    ///
    /// ```compile_fail
    /// use ascirox::camera::View;
    /// use ascirox::math::{Direction, Point, Point3};
    /// let eye = Point3::new(0.0, 0.0, 5.0);
    /// let _ = View::look_at(eye, Point::new(0.0, 0.0, 0.0), Direction::new(0.0, 1.0, 0.0));
    /// ```
    pub fn look_at(
        eye: Point<WorldSpace>,
        target: Point<WorldSpace>,
        up: Direction<WorldSpace>,
    ) -> Result<Self, CameraError> {
        let (eye, target, up) = (eye.to_vec3(), target.to_vec3(), up.to_vec3());
        if !eye.is_finite() || !target.is_finite() || !up.is_finite() {
            return Err(CameraError::NonFiniteInput);
        }

        // Widen before subtracting opposite positions near the limits of f32.
        let a = eye.to_f64_array();
        let b = target.to_f64_array();
        let back = wide::try_normalize(std::array::from_fn(|i| a[i] - b[i]))
            .ok_or(CameraError::CoincidentEyeAndTarget)?;
        let up = wide::try_normalize(up.to_f64_array()).ok_or(CameraError::InvalidUpDirection)?;
        let right = wide::cross(up, back);
        let sin_angle = wide::length_squared(right).sqrt();
        if sin_angle <= f64::from(f32::EPSILON) {
            return Err(CameraError::ParallelUpDirection);
        }
        let right = right.map(|v| v / sin_angle);
        let up = wide::cross(back, right);
        view_from_axes(eye, [right, up, back].map(Vec3::from_f64_array))
    }

    /// Builds the inverse of a camera pose. The orientation rotates the
    /// camera's local axes into world space. Rejects a non-finite position
    /// or a translation that overflows `f32`.
    pub fn from_pose(eye: Point<WorldSpace>, orientation: UnitQuat) -> Result<Self, CameraError> {
        let eye = eye.to_vec3();
        if !eye.is_finite() {
            return Err(CameraError::NonFiniteInput);
        }
        let [right, up, back, _] = orientation.to_mat4().to_cols();
        view_from_axes(eye, [right, up, back].map(|v| Vec3::new(v.x, v.y, v.z)))
    }
}

fn view_from_axes(eye: Vec3, axes: [Vec3; 3]) -> Result<View, CameraError> {
    // The rows of R^T are the camera axes. Use those same stored axes for -R^T eye.
    let [x, y, z] = axes.map(|axis| Vec4::new(axis.x, axis.y, axis.z, -axis.dot(eye)));
    let matrix = Mat4::from_cols([x, y, z, Vec4::new(0.0, 0.0, 0.0, 1.0)]).transpose();
    View::try_from_affine(matrix).ok_or(CameraError::UnrepresentableMatrix)
}
