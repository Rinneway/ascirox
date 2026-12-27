use std::f32::consts::FRAC_PI_2;

use ascirox::camera::{Camera, Perspective};
use ascirox::math::{
    ClipPosition, Direction, LocalSpace, Normal3, Point, Point3, Transform, UnitQuat, Vec3,
    WorldSpace,
};
use ascirox::mesh::{Mesh, MeshError, Triangle};

const SQUARE: [Point3; 4] = [
    Point3::new(-1.0, -1.0, 0.0),
    Point3::new(1.0, -1.0, 0.0),
    Point3::new(1.0, 1.0, 0.0),
    Point3::new(-1.0, 1.0, 0.0),
];

fn face(indices: [u32; 3]) -> Triangle {
    Triangle::new(indices).unwrap()
}

#[test]
fn square_shares_the_diagonal_and_reuses_both_allocations() {
    let positions = SQUARE.to_vec();
    let triangles = vec![face([0, 1, 2]), face([0, 2, 3])];
    let position_ptr = positions.as_ptr();
    let triangle_ptr = triangles.as_ptr();
    let mesh = Mesh::new(positions, triangles).unwrap();
    assert_eq!(mesh.positions().as_ptr(), position_ptr);
    assert_eq!(mesh.triangles().as_ptr(), triangle_ptr);
    assert_eq!(mesh.positions(), SQUARE);
    assert_eq!(mesh.triangles().len(), 2);
    let [a, b, c, d] = SQUARE;
    assert_eq!(mesh.triangle_positions(0), Some([a, b, c]));
    assert_eq!(mesh.triangle_positions(1), Some([a, c, d]));
    assert_eq!(mesh.triangle_positions(2), None);
    assert_eq!(mesh.triangle_positions(usize::MAX), None);
}

#[test]
fn winding_determines_the_front_face() {
    let first = face([0, 1, 2]);
    let mesh = Mesh::new(
        SQUARE.to_vec(),
        vec![first, face([0, 2, 3]), first.reversed()],
    )
    .unwrap();
    for (i, expected) in [Vec3::Z, Vec3::Z, -Vec3::Z].into_iter().enumerate() {
        let [a, b, c] = mesh.triangle_positions(i).unwrap();
        let normal = Normal3::try_from_edges(b - a, c - a).unwrap();
        assert_eq!(normal.to_vec3(), expected);
    }
}

#[test]
fn empty_meshes_and_unused_finite_positions_are_valid() {
    let empty = Mesh::new(vec![], vec![]).unwrap();
    assert!(empty.positions().is_empty());
    assert!(empty.triangles().is_empty());
    assert_eq!(empty.triangle_positions(0), None);
    let mesh = Mesh::new(SQUARE.to_vec(), vec![face([0, 1, 2])]).unwrap();
    assert_eq!(mesh.positions().len(), 4);
}

#[test]
fn position_indices_can_exceed_u16() {
    let mut positions = vec![SQUARE[0]; 65_537];
    positions[1] = SQUARE[1];
    positions[65_536] = SQUARE[2];
    let mesh = Mesh::new(positions, vec![face([0, 1, 65_536])]).unwrap();
    assert_eq!(
        mesh.triangle_positions(0).unwrap(),
        [SQUARE[0], SQUARE[1], SQUARE[2]]
    );
}

#[test]
fn all_positions_must_be_finite_even_when_unused() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut positions = SQUARE.to_vec();
        positions[3] = Point3::new(0.0, 1.0, bad);
        assert_eq!(
            Mesh::new(positions, vec![face([0, 1, 2])]),
            Err(MeshError::NonFinitePosition { position: 3 })
        );
    }
}

#[test]
fn out_of_bounds_errors_identify_the_first_bad_corner_and_face() {
    for indices in [[4, 5, 6], [0, 4, 2], [0, 1, 4], [0, 1, u32::MAX]] {
        let index = *indices.iter().find(|&&i| i >= 4).unwrap();
        let result = Mesh::new(SQUARE.to_vec(), vec![face([0, 1, 2]), face(indices)]);
        assert_eq!(
            result,
            Err(MeshError::IndexOutOfBounds {
                triangle: 1,
                index,
                position_count: 4
            })
        );
    }
    assert_eq!(
        Mesh::new(vec![], vec![face([0, 1, 2])]),
        Err(MeshError::IndexOutOfBounds {
            triangle: 0,
            index: 0,
            position_count: 0
        })
    );
}

#[test]
fn distinct_indices_can_still_form_a_zero_area_face() {
    for p in [
        SQUARE[0],
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(3.0, 3.0, 0.0),
    ] {
        let mut positions = SQUARE.to_vec();
        positions.push(p);
        let result = Mesh::new(positions, vec![face([0, 1, 2]), face([0, 2, 4])]);
        assert_eq!(result, Err(MeshError::DegenerateTriangle { triangle: 1 }));
    }
}

#[test]
fn nonzero_area_survives_extreme_scales_in_each_coordinate_plane() {
    let origin = Point3::new(0.0, 0.0, 0.0);
    for scale in [f32::from_bits(1), 1.0, f32::MAX] {
        let x = Point3::new(scale, 0.0, 0.0);
        let y = Point3::new(0.0, scale, 0.0);
        let z = Point3::new(0.0, 0.0, scale);
        for pair in [[x, y], [y, z], [z, x]] {
            Mesh::new(vec![origin, pair[0], pair[1]], vec![face([0, 1, 2])]).unwrap();
        }
    }
}

#[test]
fn tiny_offsets_survive_cancellation_in_any_winding() {
    let large = 2.0_f32.powi(100);
    let small = 2.0_f32.powi(-100);
    let a = Point3::new(large, large, 0.0);
    let b = Point3::new(-large, -large, 0.0);
    // The area is exactly one, but subtracting a from c loses the offset even in f64.
    let c = Point3::new(0.0, small, 0.0);
    let on_line = Point3::new(small, small, 0.0);
    for f in [face([0, 1, 2]), face([1, 2, 0]), face([2, 0, 1])] {
        for triangle in [f, f.reversed()] {
            Mesh::new(vec![a, b, c], vec![triangle]).unwrap();
            assert_eq!(
                Mesh::new(vec![a, b, on_line], vec![triangle]),
                Err(MeshError::DegenerateTriangle { triangle: 0 })
            );
        }
    }
}

#[test]
fn a_small_area_term_survives_two_cancelling_large_products() {
    let large = 2.0_f32.powi(100);
    let small = 2.0_f32.powi(-100);
    // The projected determinant is large^2 - 1 - large^2.
    let positions = vec![
        Point3::new(large, 0.0, 0.0),
        Point3::new(0.0, large, 0.0),
        Point3::new(small, large, 0.0),
    ];
    Mesh::new(positions, vec![face([0, 1, 2])]).unwrap();
}

#[test]
fn one_mesh_supports_multiple_models_and_reuses_projected_positions() {
    let mesh = Mesh::new(SQUARE.to_vec(), vec![face([0, 1, 2]), face([0, 2, 3])]).unwrap();
    let lens = Perspective::new(FRAC_PI_2, 1.0, 1.0, 2.0).unwrap();
    let camera = Camera::from_pose(Point::new(0.0, 0.0, 2.0), UnitQuat::IDENTITY, lens).unwrap();
    for offset in [-1.0, 1.0] {
        let model =
            Transform::<LocalSpace, WorldSpace>::translation(Direction::new(offset, 0.0, 0.0))
                .unwrap();
        let mvp = camera.view_projection() * model;
        let clip: Vec<ClipPosition> = mesh.positions().iter().map(|&p| mvp * p).collect();
        assert_eq!(clip.len(), 4);
        for (i, triangle) in mesh.triangles().iter().enumerate() {
            let corners = triangle.indices().map(|j| clip[j as usize]);
            for (p, projected) in mesh.triangle_positions(i).unwrap().into_iter().zip(corners) {
                let expected = p.to_vec3();
                let actual = projected.to_vec4();
                assert!((actual.x - (expected.x + offset)).abs() < 1e-6);
                assert!((actual.y - expected.y).abs() < 1e-6);
                assert_eq!((actual.z, actual.w), (2.0, 2.0));
            }
        }
    }
    assert_eq!(mesh.positions(), SQUARE);
}
