use std::f32::consts::PI;

use crate::math::{Mat4, Projection, Vec4};

use super::{CameraError, CameraProjection};

/// A symmetric perspective projection for a camera looking along negative Z.
///
/// The near plane maps to `z = 0` and the far plane to `z = w`, where
/// `w = -z_view`. The horizontal and vertical clip bounds are `[-w, w]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Perspective(Projection);

impl Perspective {
    /// Builds a projection from a vertical field of view in radians and
    /// the physical width-to-height ratio of the viewport.
    ///
    /// Requires finite parameters with `0 < fov_y < pi`, `aspect > 0` and
    /// `0 < near < far`. Returns [CameraError::UnrepresentableMatrix] if a
    /// scale rounds to zero or a matrix entry overflows `f32`.
    pub fn new(fov_y: f32, aspect: f32, near: f32, far: f32) -> Result<Self, CameraError> {
        if !(0.0 < fov_y && fov_y < PI) {
            return Err(CameraError::InvalidFov);
        }
        if !aspect.is_finite() || aspect <= 0.0 {
            return Err(CameraError::InvalidAspectRatio);
        }
        if !near.is_finite() || near <= 0.0 {
            return Err(CameraError::InvalidNearPlane);
        }
        if !far.is_finite() || far <= near {
            return Err(CameraError::InvalidFarPlane);
        }

        let [fov_y, aspect, near, far] = [fov_y, aspect, near, far].map(f64::from);
        let focal = (0.5 * fov_y).tan().recip();
        let width_scale = (focal / aspect) as f32;
        if width_scale == 0.0 {
            return Err(CameraError::UnrepresentableMatrix);
        }
        // For distance d = -z_view, z_clip = far * (d - near) / (far - near).
        let depth = far / (near - far);
        let matrix = Mat4::from_cols([
            Vec4::new(width_scale, 0.0, 0.0, 0.0),
            Vec4::new(0.0, focal as f32, 0.0, 0.0),
            Vec4::new(0.0, 0.0, depth as f32, -1.0),
            Vec4::new(0.0, 0.0, (depth * near) as f32, 0.0),
        ]);
        Projection::try_from_mat4(matrix)
            .map(Self)
            .ok_or(CameraError::UnrepresentableMatrix)
    }
}

impl CameraProjection for Perspective {
    fn projection(&self) -> Projection {
        self.0
    }
}
