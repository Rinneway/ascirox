use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, PI};

use ascirox::camera::{CameraError, CameraProjection, Perspective};
use ascirox::math::{Point, Vec4};

#[test]
fn near_and_far_map_to_zero_and_w() {
    let projection = Perspective::new(FRAC_PI_2, 1.0, 2.0, 10.0)
        .unwrap()
        .projection();
    for (distance, z) in [
        (1.0, -1.25),
        (2.0, 0.0),
        (6.0, 5.0),
        (10.0, 10.0),
        (12.0, 12.5),
    ] {
        let clip = projection * Point::new(0.0, 0.0, -distance);
        assert_eq!(clip.to_vec4(), Vec4::new(0.0, 0.0, z, distance));
    }
}

#[test]
fn vertical_fov_and_aspect_determine_all_four_corners() {
    let distance = 3.0_f32.sqrt();
    for aspect in [0.5, 1.0, 2.0] {
        let projection = Perspective::new(FRAC_PI_3, aspect, 1.0, 10.0)
            .unwrap()
            .projection();
        // At a distance of sqrt(3), a vertical FOV of 60 degrees gives half-height 1.
        for x in [-1.0, 1.0] {
            for y in [-1.0, 1.0] {
                let clip = (projection * Point::new(x * aspect, y, -distance)).to_vec4();
                assert!((clip.x - x * clip.w).abs() < 1e-6);
                assert!((clip.y - y * clip.w).abs() < 1e-6);
                assert_eq!(clip.w, distance);
            }
        }
    }
}

#[test]
fn distance_does_not_change_clip_x_or_y() {
    let projection = Perspective::new(FRAC_PI_2, 2.0, 1.0, 9.0)
        .unwrap()
        .projection();
    for distance in [-2.0, 0.0, 1.0, 4.0] {
        let clip = (projection * Point::new(2.0, -1.0, -distance)).to_vec4();
        assert!((clip.x - 1.0).abs() < 1e-6);
        assert!((clip.y + 1.0).abs() < 1e-6);
        assert_eq!(clip.w, distance);
    }
}

#[test]
fn errors_identify_the_invalid_parameter() {
    for bad in [f32::NAN, f32::NEG_INFINITY, f32::INFINITY, -1.0, 0.0] {
        assert_eq!(
            Perspective::new(bad, 1.0, 1.0, 2.0),
            Err(CameraError::InvalidFov)
        );
        assert_eq!(
            Perspective::new(1.0, bad, 1.0, 2.0),
            Err(CameraError::InvalidAspectRatio)
        );
        assert_eq!(
            Perspective::new(1.0, 1.0, bad, 2.0),
            Err(CameraError::InvalidNearPlane)
        );
        assert_eq!(
            Perspective::new(1.0, 1.0, 1.0, bad),
            Err(CameraError::InvalidFarPlane)
        );
    }
    for fov in [PI, 90.0] {
        assert_eq!(
            Perspective::new(fov, 1.0, 1.0, 2.0),
            Err(CameraError::InvalidFov)
        );
    }
    for far in [1.0, 1.5] {
        assert_eq!(
            Perspective::new(1.0, 1.0, 1.5, far),
            Err(CameraError::InvalidFarPlane)
        );
    }
}

#[test]
fn depth_coefficients_survive_extreme_plane_distances() {
    for near in [f32::from_bits(1), 1e-30, 1e30, f32::MAX * 0.5] {
        let far = 2.0 * near;
        let projection = Perspective::new(1.0, 1.0, near, far).unwrap().projection();
        let [_, _, z, w] = projection.to_mat4().to_cols();
        assert_eq!(z.z, -2.0);
        assert_eq!(w.z, -far);
        assert_eq!((projection * Point::new(0.0, 0.0, -far)).to_vec4().z, far);
    }
}

#[test]
fn finite_parameters_can_still_produce_an_unusable_matrix() {
    let tiny = f32::from_bits(1);
    let err = Err(CameraError::UnrepresentableMatrix);
    assert_eq!(Perspective::new(tiny, 1.0, 1.0, 2.0), err);
    assert_eq!(Perspective::new(1.0, tiny, 1.0, 2.0), err);
    assert_eq!(Perspective::new(PI.next_down(), f32::MAX, 1.0, 2.0), err);
    assert_eq!(Perspective::new(1.0, 1.0, f32::MAX * 0.75, f32::MAX), err);
}
