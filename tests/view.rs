use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use ascirox::camera::{CameraError, View};
use ascirox::math::{Direction, Mat4, Point, Transform, UnitQuat, Vec3, ViewSpace, WorldSpace};

const ORIGIN: Point<WorldSpace> = Point::new(0.0, 0.0, 0.0);
const UP: Direction<WorldSpace> = Direction::new(0.0, 1.0, 0.0);

fn assert_near(actual: Vec3, expected: Vec3) {
    assert!(
        (actual - expected).length() < 2e-6,
        "{actual:?} != {expected:?}"
    );
}

#[test]
fn default_axes_look_down_negative_z() {
    let view = View::look_at(ORIGIN, Point::new(0.0, 0.0, -1.0), UP).unwrap();
    assert_eq!(view.to_mat4(), Mat4::IDENTITY);
    assert_eq!(view, View::from_pose(ORIGIN, UnitQuat::IDENTITY).unwrap());
}

#[test]
fn oblique_view_corrects_the_up_hint_and_preserves_handedness() {
    let eye = Point::new(3.0, -2.0, 5.0);
    let target = Point::new(-1.0, -2.0, 2.0);
    let view = View::look_at(eye, target, Direction::new(4.0, 2.0, 3.0)).unwrap();
    assert_near((view * eye).to_vec3(), Vec3::ZERO);
    assert_near((view * target).to_vec3(), -Vec3::Z * 5.0);
    assert_near(
        (view * Direction::new(3.0, 0.0, -4.0)).to_vec3(),
        Vec3::X * 5.0,
    );
    assert_near((view * UP).to_vec3(), Vec3::Y);
    assert!((view.to_mat4().determinant() - 1.0).abs() < 1e-6);
}

#[test]
fn positive_camera_yaw_looks_toward_negative_x() {
    let eye = Point::new(3.0, 1.0, -2.0);
    let target = Point::new(1.0, 1.0, -2.0);
    let yaw = UnitQuat::rotation_y(FRAC_PI_2).unwrap();
    let view = View::from_pose(eye, yaw).unwrap();
    assert_near((view * target).to_vec3(), Vec3::new(0.0, 0.0, -2.0));
    let look_at = View::look_at(eye, target, UP).unwrap();
    let point = Point::new(1.0, 2.0, 3.0);
    assert_near((view * point).to_vec3(), (look_at * point).to_vec3());
}

#[test]
fn pose_undoes_translation_and_rotation_including_roll() {
    let eye = Point::new(2.0, -3.0, 0.5);
    let orientation = UnitQuat::from_euler(0.7, -0.3, 1.2).unwrap();
    let pose =
        Transform::<ViewSpace, WorldSpace>::from_trs(eye - ORIGIN, orientation, Vec3::ONE).unwrap();
    let view = View::from_pose(eye, orientation).unwrap();
    let p = Point::new(2.0, 1.0, -3.0);
    assert_near((view * (pose * p)).to_vec3(), p.to_vec3());
}

#[test]
fn normalization_handles_extreme_distances_and_up_lengths() {
    let tiny = f32::from_bits(1);
    let eye = Point::new(f32::MAX, 0.0, 0.0);
    let target = Point::new(-f32::MAX, 0.0, 0.0);
    let view = View::look_at(eye, target, UP * tiny).unwrap();
    assert_eq!((view * eye).to_vec3(), Vec3::ZERO);
    assert_eq!((view * ORIGIN).to_vec3(), Vec3::new(0.0, 0.0, -f32::MAX));
    let view = View::look_at(ORIGIN, Point::new(0.0, 0.0, -tiny), UP * f32::MAX).unwrap();
    assert_eq!(view.to_mat4(), Mat4::IDENTITY);
}

#[test]
fn degenerate_frames_have_distinct_errors() {
    let target = Point::new(0.0, 0.0, -1.0);
    assert_eq!(
        View::look_at(ORIGIN, ORIGIN, UP),
        Err(CameraError::CoincidentEyeAndTarget)
    );
    assert_eq!(
        View::look_at(ORIGIN, target, UP * 0.0),
        Err(CameraError::InvalidUpDirection)
    );
    for z in [1.0, -1.0] {
        for scale in [1e-20, 1.0, 1e20] {
            for y in [0.0, f32::EPSILON * 0.5] {
                let up = Direction::new(0.0, y, z) * scale;
                assert_eq!(
                    View::look_at(ORIGIN, target, up),
                    Err(CameraError::ParallelUpDirection)
                );
            }
            let up = Direction::new(0.0, f32::EPSILON * 2.0, z) * scale;
            assert_eq!(
                View::look_at(ORIGIN, target, up).unwrap().to_mat4(),
                Mat4::IDENTITY
            );
        }
    }
}

#[test]
fn non_finite_inputs_are_rejected_before_normalization() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let p = Point::new(0.0, bad, 1.0);
        let up = Direction::new(bad, 1.0, 0.0);
        let err = Err(CameraError::NonFiniteInput);
        assert_eq!(View::look_at(p, ORIGIN, UP), err);
        assert_eq!(View::look_at(ORIGIN, p, UP), err);
        assert_eq!(View::look_at(ORIGIN, Point::new(0.0, 0.0, 1.0), up), err);
        assert_eq!(View::from_pose(p, UnitQuat::IDENTITY), err);
    }
}

#[test]
fn rotated_translation_must_fit_in_f32() {
    let eye = Point::new(f32::MAX, f32::MAX, 0.0);
    let err = Err(CameraError::UnrepresentableMatrix);
    assert_eq!(View::look_at(eye, ORIGIN, UP), err);
    assert_eq!(
        View::from_pose(eye, UnitQuat::rotation_z(FRAC_PI_4).unwrap()),
        err
    );
}
