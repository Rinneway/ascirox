use ascirox::math::Vec3;

#[test]
fn copying_a_vector_keeps_its_components_independent() {
    let original = Vec3::new(1.0, 2.0, 3.0);
    let mut copy = original;
    copy.x = 4.0;
    copy.y = 5.0;
    copy.z = 6.0;

    assert_eq!((original.x, original.y, original.z), (1.0, 2.0, 3.0));
    assert_eq!(copy, Vec3::new(4.0, 5.0, 6.0));
}

#[test]
fn constants_match_the_cartesian_basis() {
    assert_eq!(Vec3::ZERO, Vec3::new(0.0, 0.0, 0.0));
    assert_eq!(Vec3::ONE, Vec3::new(1.0, 1.0, 1.0));
    assert_eq!(Vec3::X, Vec3::new(1.0, 0.0, 0.0));
    assert_eq!(Vec3::Y, Vec3::new(0.0, 1.0, 0.0));
    assert_eq!(Vec3::Z, Vec3::new(0.0, 0.0, 1.0));
}

#[test]
fn arithmetic_operates_component_by_component() {
    let a = Vec3::new(1.0, -2.0, 3.0);
    let b = Vec3::new(-4.0, 5.0, 6.0);

    assert_eq!(a + b, Vec3::new(-3.0, 3.0, 9.0));
    assert_eq!(a - b, Vec3::new(5.0, -7.0, -3.0));
    assert_eq!(-a, Vec3::new(-1.0, 2.0, -3.0));
    assert_eq!(a * -2.0, Vec3::new(-2.0, 4.0, -6.0));
    assert_eq!(b / 2.0, Vec3::new(-2.0, 2.5, 3.0));
}

#[test]
fn length_uses_all_three_components() {
    let v = Vec3::new(2.0, -3.0, 6.0);
    assert_eq!(v.length_squared(), 49.0);
    assert!((v.length() - 7.0).abs() < 1e-6);
    assert_eq!(Vec3::ZERO.length(), 0.0);
}

#[test]
fn length_handles_values_whose_squares_do_not_fit_in_f32() {
    for magnitude in [1e-30, 1e30] {
        let v = Vec3::new(3.0 * magnitude, 0.0, -4.0 * magnitude);
        assert!((v.length() / magnitude - 5.0).abs() < 1e-5);
    }
}

#[test]
fn dot_product_accounts_for_direction_and_magnitude() {
    let a = Vec3::new(1.0, -2.0, 3.0);
    let b = Vec3::new(4.0, 5.0, -6.0);
    assert_eq!(a.dot(b), -24.0);
    assert_eq!(a.dot(b), b.dot(a));
    assert_eq!(Vec3::X.dot(Vec3::Y), 0.0);
}

#[test]
fn cross_product_is_right_handed_and_perpendicular_to_both_inputs() {
    assert_eq!(Vec3::X.cross(Vec3::Y), Vec3::Z);
    assert_eq!(Vec3::Y.cross(Vec3::Z), Vec3::X);
    assert_eq!(Vec3::Z.cross(Vec3::X), Vec3::Y);
    let a = Vec3::new(1.0, -2.0, 3.0);
    let b = Vec3::new(4.0, 5.0, -6.0);
    let normal = a.cross(b);
    assert_eq!(normal, Vec3::new(-3.0, 18.0, 13.0));
    assert_eq!(normal, -b.cross(a));
    assert_eq!(normal.dot(a), 0.0);
    assert_eq!(normal.dot(b), 0.0);
    assert_eq!(a.cross(a * 2.0), Vec3::ZERO);
}

#[test]
fn normalization_preserves_direction_and_gives_unit_length() {
    let v = Vec3::new(3.0, -4.0, 0.0);
    let unit = v.try_normalize().unwrap();
    assert!((unit.length() - 1.0).abs() < 1e-6);
    assert!((unit - Vec3::new(0.6, -0.8, 0.0)).length() < 1e-6);
}

#[test]
fn normalization_rejects_zero_and_non_finite_components() {
    assert_eq!(Vec3::ZERO.try_normalize(), None);
    assert_eq!((-Vec3::ZERO).try_normalize(), None);
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(Vec3::new(bad, 2.0, 3.0).try_normalize(), None);
        assert_eq!(Vec3::new(1.0, bad, 3.0).try_normalize(), None);
        assert_eq!(Vec3::new(1.0, 2.0, bad).try_normalize(), None);
    }
}

#[test]
fn normalization_handles_the_smallest_and_largest_finite_magnitudes() {
    let expected = Vec3::new(1.0, -1.0, 1.0) / 3.0_f32.sqrt();
    for magnitude in [f32::from_bits(1), f32::MIN_POSITIVE, f32::MAX] {
        let v = Vec3::new(magnitude, -magnitude, magnitude);
        let unit = v.try_normalize().unwrap();
        assert!((unit - expected).length() < 1e-6);
    }
}
