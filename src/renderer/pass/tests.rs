use super::*;
use crate::camera::{Camera, Perspective};
use crate::math::{Direction, Point, Point3, UnitQuat};
use crate::mesh::Triangle;
use crate::renderer::Viewport;
use std::f32::consts::FRAC_PI_2;

fn camera(grid: Viewport) -> Camera<Perspective> {
    let lens = Perspective::new(FRAC_PI_2, grid.aspect_ratio(), 1.0, 10.0).unwrap();
    Camera::from_pose(Point::new(0.0, 0.0, 0.0), UnitQuat::IDENTITY, lens).unwrap()
}

#[test]
fn a_pass_keeps_the_matrix_and_borrows_the_renderers_cells() {
    let grid = Viewport::new(3, 2).unwrap();
    let mut renderer = Renderer::new(grid).unwrap();
    let cells = renderer.framebuffer.frame().glyphs().as_ptr();
    let background = Glyph::new(b'.').unwrap();
    let pass = renderer.begin_frame(&camera(grid), background);
    assert_eq!(pass.view_projection, camera(grid).view_projection());
    let frame = pass.finish().unwrap();
    assert_eq!(frame.glyphs().as_ptr(), cells);
    assert_eq!(frame.glyphs(), &[background; 6]);
    assert_eq!(frame.viewport(), grid);
}

#[test]
fn failed_resize_keeps_the_original_grid_and_storage() {
    let grid = Viewport::new(4, 2).unwrap();
    let mut renderer = Renderer::new(grid).unwrap();
    let cells = renderer.framebuffer.frame().glyphs().as_ptr();
    let oversized = Viewport::new(usize::MAX, 2).unwrap();
    assert_eq!(renderer.resize(oversized), Err(RenderError::SizeOverflow));
    assert_eq!(renderer.viewport(), grid);
    let frame = renderer
        .begin_frame(&camera(grid), Glyph::SPACE)
        .finish()
        .unwrap();
    assert_eq!(frame.glyphs().as_ptr(), cells);
    assert_eq!(frame.glyphs(), &[Glyph::SPACE; 8]);
}

#[test]
fn shared_vertices_use_one_slot_each_and_scratch_storage_survives_resize() {
    let grid = Viewport::new(8, 8).unwrap();
    let mut renderer = Renderer::new(grid).unwrap();
    let quad = Mesh::new(
        vec![
            Point3::new(-1.0, -1.0, 0.0),
            Point3::new(1.0, -1.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
            Point3::new(-1.0, 1.0, 0.0),
        ],
        vec![
            Triangle::new([0, 1, 2]).unwrap(),
            Triangle::new([0, 2, 3]).unwrap(),
        ],
    )
    .unwrap();
    let half = Mesh::new(quad.positions()[..3].to_vec(), vec![quad.triangles()[0]]).unwrap();
    let model = Transform::translation(Direction::new(0.0, 0.0, -3.0)).unwrap();
    let mark = Glyph::new(b'#').unwrap();
    let mut pass = renderer.begin_frame(&camera(grid), Glyph::SPACE);
    pass.draw_mesh(&quad, &model, RenderMode::Solid, mark)
        .unwrap();
    assert_eq!(pass.renderer.projected.len(), 4);
    let storage = pass.renderer.projected.as_ptr();
    pass.draw_mesh(&half, &model, RenderMode::Wireframe, mark)
        .unwrap();
    assert_eq!(pass.renderer.projected.len(), 3);
    assert_eq!(pass.renderer.projected.as_ptr(), storage);
    let light = DirectionalLight::new(Direction::new(0.0, 0.0, 1.0), 0.0).unwrap();
    pass.draw_lit_mesh(&quad, &model, &light, &GlyphRamp::default())
        .unwrap();
    assert_eq!(pass.renderer.projected.len(), 4);
    assert_eq!(pass.renderer.projected.as_ptr(), storage);
    assert!(pass.finish().unwrap().glyphs().contains(&mark));

    let next = Viewport::new(12, 6).unwrap();
    renderer.resize(next).unwrap();
    let mut pass = renderer.begin_frame(&camera(next), Glyph::SPACE);
    pass.draw_mesh(&quad, &model, RenderMode::Solid, mark)
        .unwrap();
    assert_eq!(pass.renderer.projected.as_ptr(), storage);
    assert_eq!(pass.finish().unwrap().viewport(), next);
}

#[test]
fn a_fill_shades_only_the_original_triangle_that_survives_clipping() {
    let grid = Viewport::new(8, 8).unwrap();
    let mut renderer = Renderer::new(grid).unwrap();
    // The first face clips to the entire viewport. The second lies to its right.
    let visible = [
        Point3::new(-8.0, -5.0, 0.0),
        Point3::new(8.0, -5.0, 0.0),
        Point3::new(0.0, 10.0, 0.0),
    ];
    let mut positions = visible.to_vec();
    positions.push(Point3::new(8.0, 5.0, 0.0));
    positions.push(Point3::new(9.0, 0.0, 0.0));
    let mesh = Mesh::new(
        positions,
        vec![
            Triangle::new([0, 1, 2]).unwrap(),
            Triangle::new([1, 3, 4]).unwrap(),
        ],
    )
    .unwrap();
    let model = Transform::translation(Direction::new(0.0, 0.0, -2.0)).unwrap();
    let mark = Glyph::new(b'#').unwrap();
    let calls = std::cell::Cell::new(0);
    let shade = |points: [Point3; 3]| {
        assert_eq!(points, visible);
        calls.set(calls.get() + 1);
        Some(mark)
    };
    let mut pass = renderer.begin_frame(&camera(grid), Glyph::SPACE);
    pass.submit(&mesh, &model, DrawStyle::Fill(shade)).unwrap();
    assert_eq!(pass.finish().unwrap().glyphs(), &[mark; 64]);
    assert_eq!(calls.get(), 1);
}

#[test]
fn a_late_vertex_error_blocks_all_draws_and_partial_output() {
    // At this aspect ratio the projection nearly doubles X.
    let grid = Viewport::new(8, 8).unwrap();
    let mut renderer = Renderer::new(grid).unwrap();
    let positions = vec![
        Point3::new(-0.5, -1.0, 0.0),
        Point3::new(0.5, -1.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
        Point3::new(f32::MAX, 0.0, 0.0),
    ];
    let first = Triangle::new([0, 1, 2]).unwrap();
    let valid = Mesh::new(positions.clone(), vec![first]).unwrap();
    let overflow = Mesh::new(positions, vec![first, Triangle::new([1, 2, 3]).unwrap()]).unwrap();
    let model = Transform::translation(Direction::new(0.0, 0.0, -3.0)).unwrap();
    let invalid = Transform::uniform_scale(f32::MAX).unwrap();
    let mark = Glyph::new(b'#').unwrap();
    let light = DirectionalLight::new(Direction::new(0.0, 0.0, 1.0), 0.0).unwrap();
    let ramp = GlyphRamp::new(".#").unwrap();
    let error = RenderError::NonFiniteVertex { vertex: 3 };
    for mode in [RenderMode::Wireframe, RenderMode::Solid] {
        let mut pass = renderer.begin_frame(&camera(grid), Glyph::SPACE);
        assert_eq!(pass.draw_mesh(&overflow, &model, mode, mark), Err(error));
        assert!(pass.renderer.framebuffer.frame().glyphs().contains(&mark));
        assert_eq!(pass.draw_mesh(&valid, &invalid, mode, mark), Err(error));
        assert_eq!(pass.draw_mesh(&valid, &model, mode, mark), Err(error));
        assert_eq!(
            pass.draw_lit_mesh(&valid, &model, &light, &ramp),
            Err(error)
        );
        assert_eq!(pass.finish().unwrap_err(), error);

        // The overflowing fourth vertex is unused in this mesh.
        let mut pass = renderer.begin_frame(&camera(grid), Glyph::SPACE);
        pass.draw_mesh(&valid, &model, mode, mark).unwrap();
        assert!(pass.finish().unwrap().glyphs().contains(&mark));
    }

    let mut pass = renderer.begin_frame(&camera(grid), Glyph::SPACE);
    assert_eq!(
        pass.draw_lit_mesh(&overflow, &model, &light, &ramp),
        Err(error)
    );
    assert!(pass.renderer.framebuffer.frame().glyphs().contains(&mark));
    assert_eq!(
        pass.draw_mesh(&valid, &model, RenderMode::Solid, mark),
        Err(error)
    );
    assert_eq!(pass.finish().unwrap_err(), error);

    let mut pass = renderer.begin_frame(&camera(grid), Glyph::SPACE);
    pass.draw_lit_mesh(&valid, &model, &light, &ramp).unwrap();
    assert!(pass.finish().unwrap().glyphs().contains(&mark));
}
