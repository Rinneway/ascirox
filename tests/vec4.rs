use ascirox::math::{ClipPosition, Direction3, Point3, Vec4};

#[test]
fn equal_cartesian_components_encode_different_homogeneous_weights() {
    const P: Vec4 = Vec4::point(Point3::new(2.0, -1.0, 3.0));
    const D: Vec4 = Vec4::direction(Direction3::new(2.0, -1.0, 3.0));
    assert_eq!(P, Vec4::new(2.0, -1.0, 3.0, 1.0));
    assert_eq!(D, Vec4::new(2.0, -1.0, 3.0, 0.0));
    assert_ne!(P, D);
}

#[test]
fn a_homogeneous_difference_encodes_the_cartesian_displacement() {
    let a = Point3::new(1.0, 3.0, -2.0);
    let b = Point3::new(4.0, -2.0, 7.0);
    let offset = Vec4::direction(b - a);
    assert_eq!(Vec4::point(b) - Vec4::point(a), offset);
    assert_eq!(Vec4::point(a) + offset, Vec4::point(b));
}

#[test]
fn translation_uses_w_to_distinguish_positions_from_displacements() {
    let shift = Vec4::direction(Direction3::new(5.0, 0.0, 0.0));
    let translate = |v: Vec4| v + shift * v.w;
    let point = Vec4::point(Point3::new(2.0, 1.0, 0.0));
    let direction = Vec4::direction(Direction3::new(2.0, 1.0, 0.0));
    assert_eq!(translate(point), Vec4::new(7.0, 1.0, 0.0, 1.0));
    assert_eq!(translate(direction), direction);
}

#[test]
fn arithmetic_includes_the_fourth_component() {
    let a = Vec4::new(2.0, 4.0, -6.0, 2.0);
    let b = Vec4::new(-1.0, 2.0, 3.0, -0.5);
    assert_eq!(a + b, Vec4::new(1.0, 6.0, -3.0, 1.5));
    assert_eq!(a - b, Vec4::new(3.0, 2.0, -9.0, 2.5));
    assert_eq!(a * -0.5, Vec4::new(-1.0, -2.0, 3.0, -1.0));
}

#[test]
fn clip_positions_preserve_coordinates_before_perspective_division() {
    for w in [-2.0, 0.0, 0.5, 8.0] {
        let projected = Vec4::new(1.0, -3.0, 5.0, w);
        assert_eq!(ClipPosition::new(projected).to_vec4(), projected);
    }
}
