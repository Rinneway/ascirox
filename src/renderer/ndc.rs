//! Normalized device coordinates after homogeneous clipping.

use crate::math::{ClipPosition, Vec4};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum NdcError {
    NonFiniteInput,
    NonPositiveW,
    OutsideClipVolume,
}

/// X and Y range from -1 to 1. Depth ranges from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct NdcPosition {
    x: f32,
    y: f32,
    z: f32,
}

impl TryFrom<ClipPosition> for NdcPosition {
    type Error = NdcError;

    fn try_from(position: ClipPosition) -> Result<Self, Self::Error> {
        let Vec4 { x, y, z, w } = position.to_vec4();
        if ![x, y, z, w].into_iter().all(f32::is_finite) {
            return Err(NdcError::NonFiniteInput);
        }
        if w <= 0.0 {
            return Err(NdcError::NonPositiveW);
        }
        if x.abs() > w || y.abs() > w || !(0.0..=w).contains(&z) {
            return Err(NdcError::OutsideClipVolume);
        }

        // A reciprocal in f32 can overflow for a valid subnormal w.
        let [x, y, z] = [x, y, z].map(|v| (f64::from(v) / f64::from(w)) as f32);
        Ok(Self { x, y, z })
    }
}

impl NdcPosition {
    pub(super) const fn to_array(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn divide(x: f32, y: f32, z: f32, w: f32) -> Result<NdcPosition, NdcError> {
        ClipPosition::new(Vec4::new(x, y, z, w)).try_into()
    }

    #[test]
    fn proportional_positions_have_the_same_normalized_coordinates() {
        for w in [f32::MIN_POSITIVE, 1.0, 4.0, f32::MAX] {
            let point = divide(0.5 * w, -0.25 * w, 0.75 * w, w).unwrap();
            assert_eq!(point.to_array(), [0.5, -0.25, 0.75]);
        }
    }

    #[test]
    fn the_smallest_positive_weight_still_supports_boundary_points() {
        let w = f32::from_bits(1);
        assert_eq!(divide(-w, w, 0.0, w).unwrap().to_array(), [-1.0, 1.0, 0.0]);
        assert_eq!(divide(w, -w, w, w).unwrap().to_array(), [1.0, -1.0, 1.0]);
    }

    #[test]
    fn every_component_must_be_finite_before_division() {
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let err = Err(NdcError::NonFiniteInput);
            assert_eq!(divide(bad, 0.0, 0.0, 1.0), err);
            assert_eq!(divide(0.0, bad, 0.0, 1.0), err);
            assert_eq!(divide(0.0, 0.0, bad, 1.0), err);
            assert_eq!(divide(0.0, 0.0, 0.0, bad), err);
        }
    }

    #[test]
    fn nonpositive_weights_have_no_perspective_image() {
        for w in [-1.0, -0.0, 0.0] {
            assert_eq!(divide(0.0, 0.0, 0.0, w), Err(NdcError::NonPositiveW));
        }
    }

    #[test]
    fn points_just_beyond_each_clip_plane_are_rejected_without_clamping() {
        let w = 2.0_f32;
        let outside = w.next_up();
        let err = Err(NdcError::OutsideClipVolume);
        for side in [-outside, outside] {
            assert_eq!(divide(side, 0.0, 0.0, w), err);
            assert_eq!(divide(0.0, side, 0.0, w), err);
        }
        // Dividing this negative depth first would round it to negative zero.
        assert_eq!(divide(0.0, 0.0, -f32::from_bits(1), w), err);
        assert_eq!(divide(0.0, 0.0, outside, w), err);
    }
}
