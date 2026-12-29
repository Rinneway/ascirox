use super::*;
use crate::camera::{Camera, Perspective};
use crate::math::{Point, UnitQuat};
use std::f32::consts::FRAC_PI_2;

const fn p(x: f32, y: f32, z: f32, w: f32) -> ClipPosition {
    ClipPosition::new(Vec4::new(x, y, z, w))
}

const CENTER: ClipPosition = p(0.0, 0.0, 0.5, 1.0);
const ORIGIN: ClipPosition = p(0.0, 0.0, 0.0, 0.0);

fn assert_inside(point: ClipPosition) {
    let Vec4 { x, y, z, w } = point.to_vec4();
    assert!(w.is_finite() && w > 0.0, "{point:?}");
    assert!(
        x.abs() <= w && y.abs() <= w && (0.0..=w).contains(&z),
        "{point:?}"
    );
}

#[test]
fn each_plane_preserves_its_boundary_and_rejects_the_outside() {
    for (outside, boundary) in [
        (p(-2.0, 0.0, 0.5, 1.0), p(-1.0, 0.0, 0.5, 1.0)),
        (p(2.0, 0.0, 0.5, 1.0), p(1.0, 0.0, 0.5, 1.0)),
        (p(0.0, -2.0, 0.5, 1.0), p(0.0, -1.0, 0.5, 1.0)),
        (p(0.0, 2.0, 0.5, 1.0), p(0.0, 1.0, 0.5, 1.0)),
        (p(0.0, 0.0, -0.5, 1.0), p(0.0, 0.0, 0.0, 1.0)),
        (p(0.0, 0.0, 1.5, 1.0), p(0.0, 0.0, 1.0, 1.0)),
    ] {
        assert_eq!(
            clip_segment([CENTER, outside]),
            Ok(Some([CENTER, boundary]))
        );
        assert_eq!(
            clip_segment([outside, CENTER]),
            Ok(Some([boundary, CENTER]))
        );
        assert_eq!(
            clip_segment([boundary, CENTER]),
            Ok(Some([boundary, CENTER]))
        );
        assert_eq!(clip_segment([outside, boundary]), Ok(Some([boundary; 2])));
        assert_eq!(clip_segment([outside; 2]), Ok(None));
    }
}

#[test]
fn endpoints_outside_different_planes_can_cross_the_entire_view() {
    for x in [3.0, f32::MAX] {
        let edge = [p(-x, 0.0, 0.5, 1.0), p(x, 0.0, 0.5, 1.0)];
        let visible = [p(-1.0, 0.0, 0.5, 1.0), p(1.0, 0.0, 0.5, 1.0)];
        assert_eq!(clip_segment(edge), Ok(Some(visible)));
    }
}

#[test]
fn intersections_interpolate_w_and_agree_in_both_directions() {
    let b = p(4.0, 0.0, 1.0, 2.0);
    let hit = p(4.0 / 3.0, 0.0, 2.0 / 3.0, 4.0 / 3.0);
    assert_eq!(clip_segment([CENTER, b]), Ok(Some([CENTER, hit])));
    assert_eq!(clip_segment([b, CENTER]), Ok(Some([hit, CENTER])));
}

#[test]
fn a_camera_edge_crossing_the_eye_is_clipped_before_division() {
    let lens = Perspective::new(FRAC_PI_2, 1.0, 1.0, 2.0).unwrap();
    let camera = Camera::from_pose(Point::new(0.0, 0.0, 0.0), UnitQuat::IDENTITY, lens).unwrap();
    let at = |z| camera.project(Point::new(0.0, 0.0, z));
    for start in [at(0.0), at(1.0)] {
        assert_eq!(
            clip_segment([start, at(-3.0)]),
            Ok(Some([at(-1.0), at(-2.0)]))
        );
    }
    assert_eq!(clip_segment([at(1.0), at(0.0)]), Ok(None));
}

#[test]
fn zero_weight_never_reaches_perspective_division() {
    assert_eq!(clip_segment([ORIGIN; 2]), Ok(None));
    assert_eq!(clip_segment([ORIGIN, CENTER]), Ok(Some([CENTER; 2])));
    let tiny = f32::from_bits(1);
    let edge = [p(-tiny, 0.0, 0.0, tiny), p(tiny, 0.0, tiny, tiny)];
    assert_eq!(clip_segment(edge), Ok(Some(edge)));
}

#[test]
fn invalid_components_are_reported_before_trivial_rejection() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let outside = p(0.0, 0.0, -1.0, 1.0);
        for invalid in [
            p(bad, 0.0, -1.0, 1.0),
            p(0.0, bad, -1.0, 1.0),
            p(0.0, 0.0, bad, 1.0),
            p(0.0, 0.0, -1.0, bad),
        ] {
            assert_eq!(
                clip_segment([outside, invalid]),
                Err(ClipError::NonFiniteInput { vertex: 1 })
            );
        }
    }
}

#[test]
fn opposite_traversals_produce_matching_clipped_edges() {
    let points = [
        p(-4.3, 0.2, 0.4, 1.0),
        p(0.3, 3.7, 0.1, 0.8),
        p(-0.2, -2.3, 1.2, 1.7),
        p(2.6, -0.8, 0.9, 0.2),
        p(0.0, 0.0, -3.2, -1.1),
        p(0.0, 0.0, 2.4, 1.1),
        CENTER,
    ];
    for a in points {
        for b in points {
            let forward = clip_segment([a, b]).unwrap();
            let reverse = clip_segment([b, a]).unwrap();
            assert_eq!(forward, reverse.map(|[b, a]| [a, b]));
            if let Some(edge) = forward {
                for point in edge {
                    assert_inside(point);
                }
                assert_eq!(clip_segment(edge), Ok(Some(edge)));
            }
        }
    }
}

#[test]
fn clipping_a_long_diagonal_preserves_both_coordinates_at_the_corners() {
    let m = f32::MAX;
    let diagonal = [p(-m, -m, 0.5, 1.0), p(m, m, 0.5, 1.0)];
    let expected = [p(-1.0, -1.0, 0.5, 1.0), p(1.0, 1.0, 0.5, 1.0)];
    assert_eq!(clip_segment(diagonal), Ok(Some(expected)));
}
