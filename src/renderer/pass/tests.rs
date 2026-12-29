use super::*;
use crate::camera::{Camera, Perspective};
use crate::math::{Point, UnitQuat};
use crate::renderer::{Glyph, Viewport};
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
