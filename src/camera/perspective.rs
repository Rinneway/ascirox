use std::f32::consts::PI;

use crate::math::{Mat4, Projection, Vec4};

use super::{CameraError, CameraProjection};

/// A symmetric perspective projection for a camera looking along negative Z.
///
/// The depth range is `0 <= z <= w`, where `w = -z_view`. The horizontal
/// and vertical clip bounds are `[-w, w]`. The stored coefficients round
/// the near and far depths toward the visible interval when necessary.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Perspective(Projection);

impl Perspective {
    /// Builds a projection from a vertical field of view in radians and
    /// the physical width-to-height ratio of the viewport.
    ///
    /// Requires finite parameters with `0 < fov_y < pi`, `aspect > 0` and
    /// `0 < near < far`. Returns [CameraError::UnrepresentableMatrix] if a
    /// scale rounds to zero, an entry overflows `f32`, or rounding would
    /// lose the finite far plane.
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
        let (scale, offset) = depth_coefficients(near, far)?;
        let matrix = Mat4::from_cols([
            Vec4::new(width_scale, 0.0, 0.0, 0.0),
            Vec4::new(0.0, focal as f32, 0.0, 0.0),
            Vec4::new(0.0, 0.0, -scale, -1.0),
            Vec4::new(0.0, 0.0, -offset, 0.0),
        ]);
        Projection::try_from_mat4(matrix)
            .map(Self)
            .ok_or(CameraError::UnrepresentableMatrix)
    }
}

// For distance d = -z_view, z_clip = scale * d - offset.
fn depth_coefficients(near: f64, far: f64) -> Result<(f32, f32), CameraError> {
    let span = far - near;
    let scale = far / span;
    if !((scale * near) as f32).is_finite() {
        return Err(CameraError::UnrepresentableMatrix);
    }

    // Try the closest slopes first. For narrow spans the offset can lose
    // more than one step of depth, so reserve room for its rounding error.
    let closest = scale as f32;
    let margin = (near * f64::from(f32::EPSILON)).max(f64::from(f32::from_bits(1)));
    let conservative = round_down(far / (span + margin));
    for slope in [closest, closest.next_down(), conservative] {
        // A slope of one gives z = d - offset <= w for every distance.
        if slope <= 1.0 {
            break;
        }
        // Tie the offset to the stored slope so z(near) cannot be negative.
        let offset = round_down(f64::from(slope) * near);
        let far_depth = (f64::from(slope) * far - f64::from(offset)) as f32;
        if far_depth <= far as f32 {
            return Ok((slope, offset));
        }
    }
    Err(CameraError::UnrepresentableMatrix)
}

fn round_down(value: f64) -> f32 {
    let rounded = value as f32;
    if f64::from(rounded) > value {
        rounded.next_down()
    } else {
        rounded
    }
}

impl CameraProjection for Perspective {
    fn projection(&self) -> Projection {
        self.0
    }
}
