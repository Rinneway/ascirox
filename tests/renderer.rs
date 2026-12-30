use std::f32::consts::FRAC_PI_2;

use ascirox::camera::{Camera, CameraProjection, Perspective};
use ascirox::lighting::DirectionalLight;
use ascirox::math::{
    Direction, LocalSpace, Mat4, Point, Point3, Projection, Transform, UnitQuat, Vec3, WorldSpace,
};
use ascirox::mesh::{Mesh, Triangle};
use ascirox::renderer::{Glyph, GlyphRamp, RenderError, RenderMode, Renderer, Viewport};

// Keep coordinates exact for cell and depth assertions. The lens need not be Copy.
struct IdentityLens;

impl CameraProjection for IdentityLens {
    fn projection(&self) -> Projection {
        Projection::try_from_mat4(Mat4::IDENTITY).unwrap()
    }
}

fn camera(x: f32) -> Camera<IdentityLens> {
    Camera::from_pose(Point::new(x, 0.0, 0.0), UnitQuat::IDENTITY, IdentityLens).unwrap()
}

fn model(x: f32, depth: f32) -> Transform<LocalSpace, WorldSpace> {
    Transform::translation(Direction::new(x, 0.0, depth)).unwrap()
}

fn square() -> Mesh {
    Mesh::new(
        vec![
            Point3::new(-0.5, -0.5, 0.0),
            Point3::new(0.5, -0.5, 0.0),
            Point3::new(0.5, 0.5, 0.0),
            Point3::new(-0.5, 0.5, 0.0),
        ],
        vec![
            Triangle::new([0, 1, 2]).unwrap(),
            Triangle::new([0, 2, 3]).unwrap(),
        ],
    )
    .unwrap()
}

#[test]
fn translating_the_camera_and_mesh_preserves_near_plane_coverage() {
    let mut renderer = Renderer::new(Viewport::new(9, 9).unwrap()).unwrap();
    let lens = Perspective::new(FRAC_PI_2, 1.0, 1.0, 11.0).unwrap();
    let mark = Glyph::new(b'#').unwrap();
    let mesh = square();
    for mode in [RenderMode::Solid, RenderMode::Wireframe] {
        let mut render = |z, distance| {
            let camera =
                Camera::from_pose(Point::new(0.0, 0.0, z), UnitQuat::IDENTITY, lens).unwrap();
            let mut pass = renderer.begin_frame(&camera, Glyph::SPACE);
            pass.draw_mesh(&mesh, &model(0.0, z - distance), mode, mark)
                .unwrap();
            pass.finish().unwrap().glyphs().to_vec()
        };
        let original = render(0.0, 1.0);
        assert!(original.contains(&mark));
        for z in [6.0, 100.0, 1_000_000.0] {
            assert_eq!(render(z, 1.0), original);
            assert!(!render(z, 0.5).contains(&mark));
        }
    }
}

#[test]
fn clipped_faces_keep_depth_ties_for_every_vertex_order() {
    let mut renderer = Renderer::new(Viewport::new(9, 9).unwrap()).unwrap();
    let positions = [
        Point3::new(-1.5, -1.25, 0.25),
        Point3::new(0.0625, -0.75, 0.75),
        Point3::new(0.0625, 0.75, 0.5),
    ];
    let first = Glyph::new(b'A').unwrap();
    let second = Glyph::new(b'B').unwrap();
    let meshes = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 2, 0],
        [1, 0, 2],
        [2, 0, 1],
        [2, 1, 0],
    ]
    .map(|order| {
        let corners = order.map(|j| positions[j]).to_vec();
        Mesh::new(corners, vec![Triangle::new([0, 1, 2]).unwrap()]).unwrap()
    });
    for original in &meshes {
        let mut pass = renderer.begin_frame(&camera(0.0), Glyph::SPACE);
        let model = model(0.0, 0.0);
        pass.draw_mesh(original, &model, RenderMode::Solid, first)
            .unwrap();
        for mesh in &meshes {
            pass.draw_mesh(mesh, &model, RenderMode::Solid, second)
                .unwrap();
        }
        let frame = pass.finish().unwrap();
        assert!(frame.glyphs().contains(&first));
        assert!(!frame.glyphs().contains(&second));
    }
}

#[test]
fn an_edge_on_face_has_no_fill_even_when_its_screen_coordinates_round() {
    let mesh = Mesh::new(
        vec![
            Point3::new(-1.0, -1.0, 0.0),
            Point3::new(-0.9, -0.9, 0.5),
            Point3::new(-0.8, -0.8, 0.25),
        ],
        vec![Triangle::new([0, 1, 2]).unwrap()],
    )
    .unwrap();
    let mark = Glyph::new(b'#').unwrap();
    let mut renderer = Renderer::new(Viewport::new(81, 81).unwrap()).unwrap();
    for mode in [RenderMode::Solid, RenderMode::Wireframe] {
        let mut pass = renderer.begin_frame(&camera(0.0), Glyph::SPACE);
        pass.draw_mesh(&mesh, &model(0.0, 0.0), mode, mark).unwrap();
        let visible = pass.finish().unwrap().glyphs().contains(&mark);
        assert_eq!(visible, mode == RenderMode::Wireframe);
    }
}

#[test]
fn subcell_faces_cover_the_center_without_rounding_to_a_point() {
    let mark = Glyph::new(b'#').unwrap();
    for size in [1, 9, 81] {
        let mut renderer = Renderer::new(Viewport::new(size, size).unwrap()).unwrap();
        for radius in [1e-8, f32::MIN_POSITIVE] {
            let mesh = Mesh::new(
                vec![
                    Point3::new(-radius, -radius, 0.5),
                    Point3::new(radius, -radius, 0.5),
                    Point3::new(0.0, radius, 0.5),
                ],
                vec![Triangle::new([0, 1, 2]).unwrap()],
            )
            .unwrap();
            let mut pass = renderer.begin_frame(&camera(0.0), Glyph::SPACE);
            pass.draw_mesh(&mesh, &model(0.0, 0.0), RenderMode::Solid, mark)
                .unwrap();
            let frame = pass.finish().unwrap();
            assert_eq!(frame.get(size / 2, size / 2), Some(mark));
            assert_eq!(frame.glyphs().iter().filter(|&&g| g == mark).count(), 1);
        }
    }
}

#[test]
fn mixed_modes_and_repeated_instances_share_depth_in_both_draw_orders() {
    let mut renderer = Renderer::new(Viewport::new(8, 8).unwrap()).unwrap();
    let mesh = square();
    let solid = (
        model(-0.25, 0.25),
        RenderMode::Solid,
        Glyph::new(b'#').unwrap(),
    );
    let wire = (
        model(0.25, 0.75),
        RenderMode::Wireframe,
        Glyph::new(b'+').unwrap(),
    );
    let mut draw = |objects| {
        let mut pass = renderer.begin_frame(&camera(0.0), Glyph::SPACE);
        for (transform, mode, glyph) in objects {
            pass.draw_mesh(&mesh, &transform, mode, glyph).unwrap();
        }
        let frame = pass.finish().unwrap();
        assert_eq!(frame.get(3, 2), Some(solid.2));
        assert_eq!(frame.get(6, 2), Some(wire.2));
        assert_eq!(frame.get(6, 4), Some(Glyph::SPACE));
        frame.glyphs().to_vec()
    };
    assert_eq!(draw([solid, wire]), draw([wire, solid]));
}

#[test]
fn ties_keep_the_first_draw_and_the_next_pass_resets_both_buffers() {
    let mut renderer = Renderer::new(Viewport::new(8, 8).unwrap()).unwrap();
    let first = Glyph::new(b'A').unwrap();
    let second = Glyph::new(b'B').unwrap();
    let mesh = square();
    let mut pass = renderer.begin_frame(&camera(0.0), Glyph::SPACE);
    for mark in [first, second] {
        pass.draw_mesh(&mesh, &model(0.0, 0.0), RenderMode::Solid, mark)
            .unwrap();
    }
    let snapshot = pass.finish().unwrap().glyphs().to_vec();
    let mut pass = renderer.begin_frame(&camera(0.5), Glyph::SPACE);
    pass.draw_mesh(&mesh, &model(0.0, 1.0), RenderMode::Solid, second)
        .unwrap();
    let frame = pass.finish().unwrap();
    assert_eq!(snapshot[3 * 8 + 3], first);
    assert_eq!(frame.get(3, 3), Some(second));
    assert_eq!(frame.get(0, 3), Some(second));
    assert_eq!(frame.get(5, 3), Some(Glyph::SPACE));
}

#[test]
fn empty_clipped_and_zero_area_faces_are_successful_no_ops() {
    let mut renderer = Renderer::new(Viewport::new(6, 4).unwrap()).unwrap();
    let mesh = square();
    let empty = Mesh::new(Vec::new(), Vec::new()).unwrap();
    let background = Glyph::new(b'.').unwrap();
    let mut pass = renderer.begin_frame(&camera(0.0), background);
    for mode in [RenderMode::Wireframe, RenderMode::Solid] {
        pass.draw_mesh(&empty, &model(0.0, 0.5), mode, Glyph::SPACE)
            .unwrap();
        pass.draw_mesh(&mesh, &model(3.0, 0.5), mode, Glyph::SPACE)
            .unwrap();
    }
    let collapsed = Transform::uniform_scale(0.0).unwrap();
    pass.draw_mesh(&mesh, &collapsed, RenderMode::Solid, Glyph::SPACE)
        .unwrap();
    assert_eq!(pass.finish().unwrap().glyphs(), &[background; 24]);
}

#[test]
fn resize_changes_the_grid_only_on_success_and_a_dropped_pass_leaves_no_trace() {
    let grid = Viewport::new(3, 3).unwrap();
    let mut renderer = Renderer::new(grid).unwrap();
    let mark = Glyph::new(b'@').unwrap();
    {
        let mut pass = renderer.begin_frame(&camera(0.0), mark);
        pass.draw_mesh(&square(), &model(0.0, 0.0), RenderMode::Solid, mark)
            .unwrap();
    }
    let oversized = Viewport::new(usize::MAX, 2).unwrap();
    assert_eq!(
        Renderer::new(oversized).err(),
        Some(RenderError::SizeOverflow)
    );
    assert_eq!(renderer.resize(oversized), Err(RenderError::SizeOverflow));
    assert_eq!(renderer.viewport(), grid);
    assert_eq!(
        renderer
            .begin_frame(&camera(0.0), Glyph::SPACE)
            .finish()
            .unwrap()
            .glyphs(),
        &[Glyph::SPACE; 9]
    );
    let resized = Viewport::with_cell_aspect(5, 2, 0.75).unwrap();
    renderer.resize(resized).unwrap();
    let frame = renderer.begin_frame(&camera(0.0), mark).finish().unwrap();
    assert_eq!(frame.viewport(), resized);
    assert_eq!(frame.rows().len(), 2);
    assert_eq!(frame.glyphs(), &[mark; 10]);
}

#[test]
fn overflowing_matrix_invalidates_only_the_active_pass() {
    let grid = Viewport::new(8, 8).unwrap();
    let lens = Perspective::new(FRAC_PI_2, grid.aspect_ratio(), 1.0, 2.0).unwrap();
    let perspective =
        Camera::from_pose(Point::new(0.0, 0.0, 0.0), UnitQuat::IDENTITY, lens).unwrap();
    let mut renderer = Renderer::new(grid).unwrap();
    let mesh = square();
    let mark = Glyph::new(b'#').unwrap();
    let valid = model(0.0, -1.5);
    let huge = Transform::uniform_scale(f32::MAX).unwrap();
    let mut pass = renderer.begin_frame(&perspective, Glyph::SPACE);
    pass.draw_mesh(&mesh, &valid, RenderMode::Solid, mark)
        .unwrap();
    assert_eq!(
        pass.draw_mesh(&mesh, &huge, RenderMode::Solid, mark),
        Err(RenderError::NonFiniteTransform)
    );
    assert_eq!(
        pass.draw_mesh(&mesh, &valid, RenderMode::Wireframe, mark),
        Err(RenderError::NonFiniteTransform)
    );
    assert_eq!(pass.finish().unwrap_err(), RenderError::NonFiniteTransform);
    let mut next = renderer.begin_frame(&perspective, Glyph::SPACE);
    next.draw_mesh(&mesh, &valid, RenderMode::Solid, mark)
        .unwrap();
    assert_eq!(next.finish().unwrap().get(4, 4), Some(mark));
}

#[test]
fn shared_vertices_can_have_different_shades_on_opposite_windings() {
    let quad = square();
    let mesh = Mesh::new(
        quad.positions().to_vec(),
        vec![quad.triangles()[0], quad.triangles()[1].reversed()],
    )
    .unwrap();
    let mut renderer = Renderer::new(Viewport::new(8, 8).unwrap()).unwrap();
    let light = DirectionalLight::new(Direction::new(0.0, 0.0, 1.0), 0.5).unwrap();
    let ramp = GlyphRamp::new(" .#").unwrap();
    let mut pass = renderer.begin_frame(&camera(0.0), Glyph::SPACE);
    pass.draw_lit_mesh(&mesh, &model(0.0, 0.5), &light, &ramp)
        .unwrap();
    let frame = pass.finish().unwrap();
    assert_eq!(frame.get(2, 2), Some(Glyph::new(b'.').unwrap()));
    assert_eq!(frame.get(5, 5), Some(Glyph::new(b'#').unwrap()));
    assert_eq!(
        frame
            .glyphs()
            .iter()
            .filter(|&&g| g != Glyph::SPACE)
            .count(),
        16
    );
}

#[test]
fn lighting_follows_transformed_edges_even_with_a_singular_scale() {
    // The local normal points along (-1, 0, 1). Scaling X by 2 and Z by
    // 0.5 changes its direction to (-0.25, 0, 1).
    let mesh = Mesh::new(
        vec![
            Point3::new(-0.5, -0.5, -0.5),
            Point3::new(0.5, -0.5, 0.5),
            Point3::new(0.0, 0.5, 0.0),
        ],
        vec![Triangle::new([0, 1, 2]).unwrap()],
    )
    .unwrap();
    let mut renderer = Renderer::new(Viewport::new(9, 9).unwrap()).unwrap();
    let light = DirectionalLight::new(Direction::new(0.0, 0.0, 1.0), 0.0).unwrap();
    let ramp = GlyphRamp::new("0123456789").unwrap();
    for (scale, expected) in [
        (Vec3::ONE, b'6'),
        (Vec3::new(2.0, 1.0, 0.5), b'9'),
        (Vec3::new(-2.0, 1.0, 0.5), b'0'),
        (Vec3::new(1.0, 1.0, 0.0), b'9'),
        (Vec3::new(1.0, 0.0, 1.0), b' '),
    ] {
        let transform =
            Transform::from_trs(Direction::new(0.0, 0.0, 0.5), UnitQuat::IDENTITY, scale).unwrap();
        let mut pass = renderer.begin_frame(&camera(0.0), Glyph::SPACE);
        pass.draw_lit_mesh(&mesh, &transform, &light, &ramp)
            .unwrap();
        assert_eq!(
            pass.finish().unwrap().get(4, 4).unwrap().as_byte(),
            expected,
            "{scale:?}"
        );
    }
}

#[test]
fn shading_uses_world_space_before_camera_rotation_or_translation_rounding() {
    let mesh = square();
    let mut renderer = Renderer::new(Viewport::new(9, 9).unwrap()).unwrap();
    let light = DirectionalLight::new(Direction::new(1.0, 0.0, 0.0), 0.0).unwrap();
    let ramp = GlyphRamp::new(".+#").unwrap();
    let rotation = UnitQuat::rotation_y(FRAC_PI_2).unwrap();
    for y in [0.0, 1.0e20] {
        let camera = Camera::from_pose(Point::new(0.0, y, 0.0), rotation, IdentityLens).unwrap();
        let transform =
            Transform::from_trs(Direction::new(0.0, y, 0.0), rotation, Vec3::ONE).unwrap();
        let mut pass = renderer.begin_frame(&camera, Glyph::SPACE);
        pass.draw_lit_mesh(&mesh, &transform, &light, &ramp)
            .unwrap();
        assert_eq!(
            pass.finish().unwrap().get(4, 4),
            Some(Glyph::new(b'#').unwrap())
        );
    }
}

#[test]
fn a_clipped_triangle_keeps_its_original_shade_across_the_entire_fan() {
    let mut renderer = Renderer::new(Viewport::new(21, 21).unwrap()).unwrap();
    let lens = Perspective::new(FRAC_PI_2, 1.0, 1.0, 10.0).unwrap();
    let camera = Camera::from_pose(Point::new(0.0, 0.0, 0.0), UnitQuat::IDENTITY, lens).unwrap();
    let mesh = Mesh::new(
        vec![
            Point3::new(-4.0, -3.0, -0.25),
            Point3::new(4.0, -3.0, -4.25),
            Point3::new(0.0, 4.0, -2.25),
        ],
        vec![Triangle::new([0, 1, 2]).unwrap()],
    )
    .unwrap();
    let light = DirectionalLight::new(Direction::new(1.0, 0.0, 0.0), 0.0).unwrap();
    let ramp = GlyphRamp::new("0123456789").unwrap();
    // z = -0.5 x - 2.25, so the brightness is 1 / sqrt(5).
    let expected = Glyph::new(b'4').unwrap();
    let transform = model(0.0, 0.0);
    let mut pass = renderer.begin_frame(&camera, Glyph::SPACE);
    pass.draw_mesh(&mesh, &transform, RenderMode::Solid, expected)
        .unwrap();
    let reference = pass.finish().unwrap().glyphs().to_vec();
    assert!(reference.contains(&expected));
    assert!(reference.contains(&Glyph::SPACE));
    let mut pass = renderer.begin_frame(&camera, Glyph::SPACE);
    pass.draw_lit_mesh(&mesh, &transform, &light, &ramp)
        .unwrap();
    assert_eq!(pass.finish().unwrap().glyphs(), reference);
}

#[test]
fn a_lit_space_occludes_solid_and_wireframe_fragments_and_respects_ties() {
    let mut renderer = Renderer::new(Viewport::new(8, 8).unwrap()).unwrap();
    let mesh = square();
    let light = DirectionalLight::new(Direction::new(0.0, 0.0, -1.0), 0.0).unwrap();
    let ramp = GlyphRamp::new(" #").unwrap();
    let mark = Glyph::new(b'+').unwrap();
    let background = Glyph::new(b'-').unwrap();
    // Both the solid square and its wireframe diagonal cover (4, 4).
    for mode in [RenderMode::Solid, RenderMode::Wireframe] {
        for (depth, expected) in [(0.25, mark), (0.5, mark), (0.75, Glyph::SPACE)] {
            let mut pass = renderer.begin_frame(&camera(0.0), background);
            pass.draw_mesh(&mesh, &model(0.0, depth), mode, mark)
                .unwrap();
            pass.draw_lit_mesh(&mesh, &model(0.0, 0.5), &light, &ramp)
                .unwrap();
            assert_eq!(pass.finish().unwrap().get(4, 4), Some(expected));

            let mut pass = renderer.begin_frame(&camera(0.0), background);
            pass.draw_lit_mesh(&mesh, &model(0.0, depth), &light, &ramp)
                .unwrap();
            pass.draw_mesh(&mesh, &model(0.0, 0.5), mode, mark).unwrap();
            let expected = if depth > 0.5 { mark } else { Glyph::SPACE };
            assert_eq!(pass.finish().unwrap().get(4, 4), Some(expected));
        }
    }
}
