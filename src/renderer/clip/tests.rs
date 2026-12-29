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

const INSIDE: [ClipPosition; 3] = [
    p(-1.0, -1.0, 0.0, 1.0),
    p(1.0, -1.0, 1.0, 1.0),
    p(0.0, 1.0, 0.5, 1.0),
];

// In the coordinates (x, y, 2z - 1), the triangle lies on x + y + (2z - 1) = 0.
// The cube cuts a hexagon in that plane. The triangle trims alternate corners.
const NINE_CORNERS: [ClipPosition; 3] = [
    p(1.5, 0.0, -0.25, 1.0),
    p(-1.5, 1.5, 0.5, 1.0),
    p(0.0, -1.5, 1.25, 1.0),
];

#[test]
fn triangle_preserves_boundary_vertices_and_input_order() {
    let [a, b, c] = INSIDE;
    for triangle in [INSIDE, [c, b, a], [b, c, a]] {
        assert_eq!(clip_triangle(triangle).unwrap().vertices(), triangle);
    }
}

#[test]
fn near_plane_cuts_one_corner_with_the_same_hits_as_wireframe_edges() {
    let a = p(0.0, 0.5, -1.0, 1.0);
    let b = p(-1.0, -1.0, 1.0, 3.0);
    let c = p(1.0, -1.0, 1.0, 3.0);
    let left = p(-0.5, -0.25, 0.0, 2.0);
    let right = p(0.5, -0.25, 0.0, 2.0);
    let polygon = clip_triangle([a, b, c]).unwrap();
    assert_eq!(polygon.vertices(), [right, left, b, c]);
    assert_eq!(clip_segment([b, a]), Ok(Some([b, left])));
    assert_eq!(clip_segment([a, c]), Ok(Some([right, c])));
    assert_eq!(
        clip_triangle([a, c, b]).unwrap().vertices(),
        [left, right, c, b]
    );
}

#[test]
fn all_corners_can_be_outside_a_visible_triangle() {
    let triangle = [
        p(-4.0, -2.0, 0.5, 1.0),
        p(4.0, -2.0, 0.5, 1.0),
        p(0.0, 4.0, 0.5, 1.0),
    ];
    let clipped = clip_triangle(triangle).unwrap();
    assert_eq!(clipped.vertices().len(), 4);
    for x in [-1.0, 1.0] {
        for y in [-1.0, 1.0] {
            assert!(clipped.vertices().contains(&p(x, y, 0.5, 1.0)));
        }
    }
}

#[test]
fn all_six_planes_can_contribute_to_a_nine_corner_polygon() {
    let polygon = clip_triangle(NINE_CORNERS).unwrap();
    let vertices = polygon.vertices();
    assert_eq!(vertices.len(), 9);
    for (i, &v) in vertices.iter().enumerate() {
        assert_inside(v);
        assert!(!vertices[..i].contains(&v));
        let Vec4 { x, y, z, .. } = v.to_vec4();
        assert_eq!(x + y + 2.0 * z, 1.0);
    }
    for plane in PLANES {
        let on_plane = vertices
            .iter()
            .filter(|&&v| plane.evaluate(widen([v]).unwrap()[0]) == 0.0)
            .count();
        assert_eq!(on_plane, 2);
    }
}

#[test]
fn a_corner_on_the_plane_is_emitted_once_even_next_to_an_outside_edge() {
    let on = p(1.0, 1.0, 0.5, 1.0);
    let out = p(2.0, 0.0, 0.5, 1.0);
    let cut = p(1.0, 0.0, 0.5, 1.0);
    assert_eq!(
        clip_triangle([on, out, CENTER]).unwrap().vertices(),
        [on, cut, CENTER]
    );
    assert_eq!(
        clip_triangle([CENTER, out, on]).unwrap().vertices(),
        [CENTER, cut, on]
    );
}

#[test]
fn empty_and_lower_dimensional_intersections_have_no_filled_face() {
    let [a, b, _] = INSIDE;
    let below = p(0.0, -2.0, 0.5, 1.0);
    for triangle in [
        [below, below, below],
        [a, b, below],
        [a, below, below],
        [ORIGIN, a, b],
        [a, b, a],
        [p(0.0, 0.0, 0.0, -1.0); 3],
    ] {
        assert!(clip_triangle(triangle).unwrap().vertices().is_empty());
    }
}

#[test]
fn an_edge_on_triangle_stays_empty_when_clipping_changes_its_corners() {
    // All three points project onto 2x + y = 1, with different weights.
    let a = p(-2.0, 5.0, 0.5, 1.0);
    let b = p(1.0, 0.0, 1.5, 2.0);
    let c = p(2.0, -1.0, 1.0, 3.0);
    assert!(clip_triangle([a, b, c]).unwrap().vertices().is_empty());
    let tilted = p(2.0, (-1.0_f32).next_up(), 1.0, 3.0);
    assert!(!clip_triangle([a, b, tilted]).unwrap().vertices().is_empty());
}

#[test]
fn rounding_tolerance_alone_cannot_discard_a_thin_triangle() {
    let a = p(-1.0, -1.0, 0.5, 1.0);
    let b = p(1.0, 1.0, 0.5, 1.0);
    let c = p(0.0, f32::from_bits(1), 0.5, 1.0);
    assert_eq!(clip_triangle([a, b, c]).unwrap().vertices(), [a, b, c]);
}

#[test]
fn triangle_checks_all_vertices_even_when_behind_the_camera() {
    let behind = p(0.0, 0.0, -1.0, -1.0);
    for vertex in 0..3 {
        let mut triangle = [behind; 3];
        triangle[vertex] = p(0.0, f32::NAN, -1.0, -1.0);
        assert_eq!(
            clip_triangle(triangle).unwrap_err(),
            ClipError::NonFiniteInput { vertex }
        );
    }
}

#[test]
fn empty_and_uncut_polygons_yield_zero_and_one_triangle() {
    let empty = clip_triangle([ORIGIN; 3]).unwrap();
    assert_eq!(empty.triangles().next(), None);
    let triangle = clip_triangle(INSIDE).unwrap();
    assert!(triangle.triangles().eq([INSIDE]));
}

#[test]
fn a_fan_preserves_winding_and_covers_the_polygon_once() {
    fn signed_area([a, b, c]: [ClipPosition; 3]) -> f64 {
        let [a, b, c] = [a, b, c].map(|v| v.to_vec4());
        let (ab, ac) = (b - a, c - a);
        f64::from(ab.x) * f64::from(ac.y) - f64::from(ab.y) * f64::from(ac.x)
    }

    let [a, b, c] = NINE_CORNERS;
    for (triangle, sign) in [([a, b, c], 1.0), ([a, c, b], -1.0)] {
        let polygon = clip_triangle(triangle).unwrap();
        let v = polygon.vertices();
        let mut fan = polygon.triangles();
        let mut total = 0.0;
        for i in 2..9 {
            let face = fan.next().unwrap();
            assert_eq!(face, [v[0], v[i - 1], v[i]]);
            let area = signed_area(face);
            assert!(area * sign > 0.0);
            total += area;
        }
        assert_eq!(fan.next(), None);
        // The clipped hexagon has xy area 3 minus three corner triangles
        // of area 1/8 each. The cross product measures twice that area.
        assert_eq!(total, sign * 5.25);
    }
}

#[test]
fn indexed_mesh_reaches_a_filled_quad_and_three_original_wireframe_edges() {
    use crate::math::{Direction, LocalSpace, Point3, Transform, WorldSpace};
    use crate::mesh::{Mesh, Triangle};

    let mesh = Mesh::new(
        vec![
            Point3::new(0.0, 0.5, 1.5),
            Point3::new(-1.0, -1.0, 0.0),
            Point3::new(1.0, -1.0, 0.0),
        ],
        vec![Triangle::new([0, 1, 2]).unwrap()],
    )
    .unwrap();
    let lens = Perspective::new(FRAC_PI_2, 1.0, 1.0, 2.0).unwrap();
    let camera = Camera::from_pose(Point::new(0.0, 0.0, 0.0), UnitQuat::IDENTITY, lens).unwrap();
    let model =
        Transform::<LocalSpace, WorldSpace>::translation(Direction::new(0.0, 0.0, -2.0)).unwrap();
    let mvp = camera.view_projection() * model;
    let corners = mesh.triangle_positions(0).unwrap().map(|p| mvp * p);
    let [a, b, c] = corners;
    let [left, _] = clip_segment([a, b]).unwrap().unwrap();
    let [_, right] = clip_segment([c, a]).unwrap().unwrap();
    assert_eq!(clip_segment([b, c]), Ok(Some([b, c])));
    assert_eq!(left.to_vec4().z, 0.0);
    assert_eq!(right.to_vec4().z, 0.0);
    let polygon = clip_triangle(corners).unwrap();
    assert!(polygon.triangles().eq([[right, left, b], [right, b, c]]));
}
