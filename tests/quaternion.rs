use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};

use ascirox::math::{Direction, Direction3, Mat4, UnitQuat, Vec3, WorldSpace};

fn assert_near(actual: Vec3, expected: Vec3) {
    assert!(
        (actual - expected).length() < 2e-6,
        "{actual:?} != {expected:?}"
    );
}

fn assert_unit(q: UnitQuat) {
    let squared_norm: f32 = q.to_array().iter().map(|v| v * v).sum();
    assert!((squared_norm - 1.0).abs() < 3e-7, "{q:?}");
}

#[test]
fn identity_is_scalar_last_and_preserves_space() {
    let q = UnitQuat::IDENTITY;
    assert_eq!(q.to_array(), [0.0, 0.0, 0.0, 1.0]);
    assert_eq!(q.to_mat4(), Mat4::IDENTITY);
    let d = Direction::<WorldSpace>::new(2.0, -3.0, 1.0);
    let rotated: Direction<WorldSpace> = q.rotate_direction(d);
    assert_eq!(rotated, d);
}

#[test]
fn normalization_handles_extreme_inputs_and_both_signs() {
    let x = Direction3::new(1.0, 0.0, 0.0);
    for k in [f32::from_bits(1), 1.0, f32::MAX] {
        let q = UnitQuat::try_new(0.0, 0.0, k, k).unwrap();
        let negative = UnitQuat::try_new(0.0, 0.0, -k, -k).unwrap();
        assert_unit(q);
        assert_eq!(q.to_array(), [0.0, 0.0, FRAC_1_SQRT_2, FRAC_1_SQRT_2]);
        assert_eq!(q.to_mat4(), negative.to_mat4());
        assert_near(q.rotate_direction(x).to_vec3(), Vec3::Y);
    }
}

#[test]
fn invalid_components_axes_and_angles_are_rejected() {
    let zero = Direction3::new(0.0, 0.0, 0.0);
    assert!(UnitQuat::try_new(0.0, -0.0, 0.0, 0.0).is_none());
    assert!(UnitQuat::try_from_axis_angle(zero, 0.0).is_none());
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(UnitQuat::try_new(1.0, bad, 0.0, 0.0).is_none());
        assert!(UnitQuat::try_new(1.0, 0.0, 0.0, bad).is_none());
        assert!(UnitQuat::try_from_axis_angle(Direction3::new(bad, 1.0, 0.0), PI).is_none());
        assert!(UnitQuat::try_from_axis_angle(Direction3::new(0.0, 1.0, 0.0), bad).is_none());
        assert!(UnitQuat::rotation_x(bad).is_none());
        assert!(UnitQuat::rotation_y(bad).is_none());
        assert!(UnitQuat::rotation_z(bad).is_none());
        assert!(UnitQuat::from_euler(bad, 0.0, 0.0).is_none());
        assert!(UnitQuat::from_euler(0.0, bad, 0.0).is_none());
        assert!(UnitQuat::from_euler(0.0, 0.0, bad).is_none());
    }
}

#[test]
fn positive_quarter_turns_follow_the_right_hand_rule() {
    let x = Direction3::new(1.0, 0.0, 0.0);
    let y = Direction3::new(0.0, 1.0, 0.0);
    let z = Direction3::new(0.0, 0.0, 1.0);
    let rx = UnitQuat::rotation_x(FRAC_PI_2).unwrap();
    let ry = UnitQuat::rotation_y(FRAC_PI_2).unwrap();
    let rz = UnitQuat::rotation_z(FRAC_PI_2).unwrap();
    assert_near(rx.rotate_direction(y).to_vec3(), Vec3::Z);
    assert_near(ry.rotate_direction(z).to_vec3(), Vec3::X);
    assert_near(rz.rotate_direction(x).to_vec3(), Vec3::Y);
}

#[test]
fn axis_angle_uses_orientation_and_ignores_axis_magnitude() {
    let x = Direction3::new(1.0, 0.0, 0.0);
    for k in [f32::from_bits(1), 1.0, f32::MAX] {
        let axis = Direction3::new(k, k, k);
        let q = UnitQuat::try_from_axis_angle(axis, 2.0 * PI / 3.0).unwrap();
        assert_near(q.rotate_direction(x).to_vec3(), Vec3::Y);
        let opposite = UnitQuat::try_from_axis_angle(axis * -1.0, 2.0 * PI / 3.0).unwrap();
        assert_near(opposite.rotate_direction(x).to_vec3(), Vec3::Z);
    }
}

#[test]
fn euler_xyz_uses_fixed_axes_and_right_to_left_composition() {
    let angles = [30.0_f32, -45.0, 60.0].map(f32::to_radians);
    let [x, y, z] = angles;
    let input = Direction3::new(2.0, -1.0, 3.0);
    // Independent reference from multiplying the three axis rotation matrices.
    let expected = Vec3::new(2.014_363, -1.243_071_9, 2.897_777_6);
    let euler = UnitQuat::from_euler(x, y, z).unwrap();
    let rx = UnitQuat::rotation_x(x).unwrap();
    let ry = UnitQuat::rotation_y(y).unwrap();
    let rz = UnitQuat::rotation_z(z).unwrap();
    assert_near(euler.rotate_direction(input).to_vec3(), expected);
    assert_near((rz * ry * rx).rotate_direction(input).to_vec3(), expected);
    assert!(((rx * ry * rz).rotate_direction(input).to_vec3() - expected).length() > 0.5);
}

#[test]
fn inverse_undoes_rotation_and_matrix_stays_orthogonal() {
    let q = UnitQuat::from_euler(-0.74, 1.85, 0.06).unwrap();
    let d = Direction3::new(1.0, -1.0, 3.0);
    let rotated = q.rotate_direction(d);
    assert_near(q.inverse().rotate_direction(rotated).to_vec3(), d.to_vec3());
    assert_near((q.inverse() * q).rotate_direction(d).to_vec3(), d.to_vec3());
    assert!((rotated.to_vec3().length() - d.to_vec3().length()).abs() < 1e-6);
    let matrix = q.to_mat4();
    assert_eq!(matrix.transpose(), q.inverse().to_mat4());
    assert!((matrix.determinant() - 1.0).abs() < 1e-6);
}

#[test]
fn an_exact_quarter_turn_does_not_leak_into_the_original_axis() {
    let q = UnitQuat::try_new(0.0, 1.0, 0.0, 1.0).unwrap();
    let d = Direction3::new(1e20, 0.0, 0.0);
    assert_eq!(q.rotate_direction(d), Direction3::new(0.0, 0.0, -1e20));
}

#[test]
fn a_small_diagonal_survives_cancelling_quaternion_squares() {
    let t = 2.0_f32.powi(-40);
    let q = UnitQuat::try_new(t, 1.0, 0.0, 1.0).unwrap();
    // The first diagonal is t^2 / (2 + t^2), rounded to f32.
    assert_eq!(q.to_mat4().to_cols()[0].x, 0.5 * t * t);
}

#[test]
fn rotate_direction_preserves_terms_too_small_for_a_stored_matrix() {
    let tiny = 2.0_f32.powi(-100);
    let q = UnitQuat::try_new(tiny, tiny, 0.0, 1.0).unwrap();
    let d = Direction3::new(tiny.recip(), 0.0, 0.0);
    assert_eq!(q.rotate_direction(d).to_vec3().y, 2.0 * tiny);
}

#[test]
fn quaternion_multiplication_preserves_a_small_term_after_cancellation() {
    let t = 2.0_f32.powi(-40);
    let a = UnitQuat::try_new(0.0, 1.0, 1.0, t).unwrap();
    let b = UnitQuat::try_new(t, 1.0, 1.0, 0.0).unwrap();
    // The x numerator is t^2 + 1 - 1.
    assert_eq!((a * b).to_array()[0], 0.5 * t * t);
}

#[test]
fn repeated_composition_keeps_a_unit_quaternion() {
    let step = UnitQuat::from_euler(0.0007, 0.001, -0.002).unwrap();
    let mut orientation = UnitQuat::IDENTITY;
    for _ in 0..100_000 {
        orientation = step * orientation;
    }
    assert_unit(orientation);
    assert!((orientation.to_mat4().determinant() - 1.0).abs() < 1e-6);
}
