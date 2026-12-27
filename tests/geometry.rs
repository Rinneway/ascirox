use ascirox::math::{Direction3, Normal3, Point3, Vec3};

#[test]
fn subtracting_positions_and_applying_the_displacement_are_inverses() {
    let a = Point3::new(1.0, -2.0, 7.0);
    let b = Point3::new(5.0, 4.0, -1.0);
    let offset: Direction3 = b - a;

    assert_eq!(offset, Direction3::new(4.0, 6.0, -8.0));
    assert_eq!(a + offset, b);
    assert_eq!(b - offset, a);
    assert_eq!(a - a, Direction3::new(0.0, 0.0, 0.0));
    assert_eq!(a + offset * 0.5, Point3::new(3.0, 1.0, 3.0));
}

#[test]
fn displacements_compose_without_losing_magnitude() {
    let a = Direction3::new(1.0, -3.0, 2.0);
    let b = Direction3::new(4.0, 2.0, 0.0);
    assert_eq!((a + b).to_vec3(), Vec3::new(5.0, -1.0, 2.0));
    assert_eq!((a - b).to_vec3(), Vec3::new(-3.0, -5.0, 2.0));
    assert_eq!((a * -2.0).to_vec3(), Vec3::new(-2.0, 6.0, -4.0));
}

#[test]
fn normal_is_unit_length_and_follows_edge_order() {
    let a = Direction3::new(1.0, -2.0, 3.0);
    let b = Direction3::new(4.0, 5.0, -6.0);
    let n = Normal3::try_from_edges(a, b).unwrap().to_vec3();
    assert!((n.length() - 1.0).abs() < 1e-6);
    assert!(n.dot(a.to_vec3()).abs() < 1e-6);
    assert!(n.dot(b.to_vec3()).abs() < 1e-6);
    assert_eq!(Normal3::try_from_edges(b, a).unwrap().to_vec3(), -n);
}

#[test]
fn degenerate_and_non_finite_edges_have_no_unit_normal() {
    let a = Direction3::new(1.0, -2.0, 3.0);
    for b in [
        a * 0.0,
        a * -2.0,
        Direction3::new(f32::NAN, 1.0, 0.0),
        Direction3::new(0.0, f32::INFINITY, 1.0),
    ] {
        assert_eq!(Normal3::try_from_edges(a, b), None);
        assert_eq!(Normal3::try_from_edges(b, a), None);
    }
}

#[test]
fn normal_survives_extreme_edge_lengths() {
    for length in [f32::from_bits(1), 1.0, f32::MAX] {
        let a = Direction3::new(length, 0.0, 0.0);
        let b = Direction3::new(0.0, length, 0.0);
        let normal = Normal3::try_from_edges(a, b).expect("perpendicular finite edges");
        assert_eq!(normal.to_vec3(), Vec3::Z);
    }
}
