//! Project indexed geometry and inspect the resulting terminal cells.

use super::Viewport;
use crate::camera::{Camera, Perspective};
use crate::math::{
    ClipPosition, ClipSpace, Direction, LocalSpace, Point, Point3, Transform, UnitQuat, WorldSpace,
};
use crate::mesh::{Mesh, Triangle};
use crate::renderer::Glyph;
use crate::renderer::clip::{clip_segment, clip_triangle};
use crate::renderer::framebuffer::Framebuffer;
use crate::renderer::line::rasterize_line;
use crate::renderer::test_support::{rows, screen};
use crate::renderer::triangle::rasterize_triangle;
use std::f32::consts::FRAC_PI_2;

fn triangle_mesh(size: f32) -> Mesh {
    Mesh::new(
        vec![
            Point3::new(0.0, size, 0.0),
            Point3::new(-size, -size, 0.0),
            Point3::new(size, -size, 0.0),
        ],
        vec![Triangle::new([0, 1, 2]).unwrap()],
    )
    .unwrap()
}

fn projection(grid: Viewport, y: f32, z: f32) -> Transform<LocalSpace, ClipSpace> {
    let lens = Perspective::new(FRAC_PI_2, grid.aspect_ratio(), 1.0, 20.0).unwrap();
    let camera = Camera::from_pose(Point::new(0.0, 0.0, 0.0), UnitQuat::IDENTITY, lens).unwrap();
    let model =
        Transform::<LocalSpace, WorldSpace>::translation(Direction::new(0.0, y, z)).unwrap();
    camera.view_projection() * model
}

fn fill(buffer: &mut Framebuffer, face: [ClipPosition; 3], glyph: Glyph) {
    let grid = buffer.frame().viewport();
    for triangle in clip_triangle(face).unwrap().triangles() {
        rasterize_triangle(buffer, triangle.map(|p| screen(grid, p)), glyph);
    }
}

#[test]
fn projected_wireframe_keeps_the_original_edges_when_the_tip_leaves_the_grid() {
    let mesh = triangle_mesh(6.0);
    let grid = Viewport::new(17, 9).unwrap();
    let mut buffer = Framebuffer::new(grid).unwrap();
    let mut draw = |offset_y| {
        buffer.clear(Glyph::new(b'.').unwrap());
        let mvp = projection(grid, offset_y, -9.0);
        let [a, b, c] = mesh.triangle_positions(0).unwrap().map(|p| mvp * p);
        for edge in [[a, b], [b, c], [c, a]] {
            if let Some(clipped) = clip_segment(edge).unwrap() {
                let endpoints = clipped.map(|p| screen(grid, p));
                rasterize_line(&mut buffer, endpoints, Glyph::new(b'#').unwrap());
            }
        }
        let output = rows(&buffer);
        println!("\n{}", output.join("\n"));
        output
    };

    assert_eq!(
        draw(0.0),
        [
            ".................",
            "........#........",
            ".......#.#.......",
            "......#...#......",
            ".....#.....#.....",
            "....#.......#....",
            "...#.........#...",
            "..#############..",
            ".................",
        ]
    );

    // Clipping the two sides leaves a gap at the top instead of a new edge.
    let clipped = draw(6.5);
    assert_eq!(
        clipped[..5],
        [
            ".....##...##.....",
            ".....#.....#.....",
            "....#.......#....",
            "...#.........#...",
            "..#############..",
        ]
    );
    assert!(clipped[5..].iter().all(|row| !row.contains('#')));
}

#[test]
fn projected_fill_covers_a_clipped_fan_without_a_seam() {
    let mesh = triangle_mesh(7.0);
    let grid = Viewport::new(17, 9).unwrap();
    let mut buffer = Framebuffer::new(grid).unwrap();
    let mut draw = |offset_y| {
        buffer.clear(Glyph::new(b'.').unwrap());
        let mvp = projection(grid, offset_y, -9.0);
        let face = mesh.triangle_positions(0).unwrap().map(|p| mvp * p);
        fill(&mut buffer, face, Glyph::new(b'#').unwrap());
        let output = rows(&buffer);
        println!("\n{}", output.join("\n"));
        output
    };

    let full = draw(0.0);
    assert_eq!(
        full,
        [
            ".................",
            "........#........",
            ".......###.......",
            "......#####......",
            ".....#######.....",
            "....#########....",
            "...###########...",
            "..#############..",
            ".................",
        ]
    );

    // A six-unit translation moves the triangle up exactly three rows.
    // The clipped quadrilateral must cover the same cells as the shifted image.
    let clipped = draw(6.0);
    assert_eq!(clipped[..6], full[3..]);
    assert!(clipped[6..].iter().all(|row| row == "................."));
}

#[test]
fn projected_fill_resolves_intersecting_faces_in_both_draw_orders() {
    // Both faces project to the same outline. The left corner of the first
    // face and the right corner of the second face are closer to the camera.
    let mesh = Mesh::new(
        vec![
            Point3::new(0.0, 2.5, 1.0),
            Point3::new(-2.5, -2.5, 1.0),
            Point3::new(5.0, -5.0, -2.0),
            Point3::new(-5.0, -5.0, -2.0),
            Point3::new(2.5, -2.5, 1.0),
        ],
        vec![
            Triangle::new([0, 1, 2]).unwrap(),
            Triangle::new([0, 3, 4]).unwrap(),
        ],
    )
    .unwrap();
    let grid = Viewport::new(18, 9).unwrap();
    let mvp = projection(grid, 0.0, -4.0);
    let mut buffer = Framebuffer::new(grid).unwrap();
    let marks = [Glyph::new(b'#').unwrap(), Glyph::new(b'+').unwrap()];
    let mut draw = |order: [usize; 2]| {
        buffer.clear(Glyph::new(b'.').unwrap());
        for i in order {
            let face = mesh.triangle_positions(i).unwrap().map(|p| mvp * p);
            fill(&mut buffer, face, marks[i]);
        }
        rows(&buffer)
    };
    let output = draw([0, 1]);
    println!("\n{}", output.join("\n"));
    assert_eq!(output, draw([1, 0]));
    assert_eq!(
        output,
        [
            "..................",
            "........#+........",
            ".......##++.......",
            "......###+++......",
            ".....####++++.....",
            "....#####+++++....",
            "...######++++++...",
            "..#######+++++++..",
            "..................",
        ]
    );
}
