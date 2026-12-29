//! Project indexed geometry and inspect the resulting terminal cells.

use crate::camera::{Camera, Perspective};
use crate::math::{Direction, Point, Point3, Transform, UnitQuat};
use crate::mesh::{Mesh, Triangle};
use crate::renderer::{Frame, Glyph, RenderMode, Renderer, Viewport};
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

fn camera(grid: Viewport) -> Camera<Perspective> {
    let lens = Perspective::new(FRAC_PI_2, grid.aspect_ratio(), 1.0, 20.0).unwrap();
    Camera::from_pose(Point::new(0.0, 0.0, 0.0), UnitQuat::IDENTITY, lens).unwrap()
}

fn rows(frame: Frame<'_>) -> Vec<String> {
    frame
        .rows()
        .map(|row| row.iter().map(|g| g.as_char()).collect())
        .collect()
}

fn preview(size: f32, mode: RenderMode) -> impl FnMut(f32) -> Vec<String> {
    let mesh = triangle_mesh(size);
    let grid = Viewport::new(17, 9).unwrap();
    let camera = camera(grid);
    let mut renderer = Renderer::new(grid).unwrap();
    move |offset_y| {
        let mut pass = renderer.begin_frame(&camera, Glyph::new(b'.').unwrap());
        let model = Transform::translation(Direction::new(0.0, offset_y, -9.0)).unwrap();
        pass.draw_mesh(&mesh, &model, mode, Glyph::new(b'#').unwrap())
            .unwrap();
        let output = rows(pass.finish().unwrap());
        println!("\n{}", output.join("\n"));
        output
    }
}

#[test]
fn projected_wireframe_keeps_the_original_edges_when_the_tip_leaves_the_grid() {
    let mut draw = preview(6.0, RenderMode::Wireframe);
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
    let mut draw = preview(7.0, RenderMode::Solid);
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
    let tip = Point3::new(0.0, 2.5, 1.0);
    let meshes = [
        [
            tip,
            Point3::new(-2.5, -2.5, 1.0),
            Point3::new(5.0, -5.0, -2.0),
        ],
        [
            tip,
            Point3::new(-5.0, -5.0, -2.0),
            Point3::new(2.5, -2.5, 1.0),
        ],
    ]
    .map(|points| Mesh::new(points.to_vec(), vec![Triangle::new([0, 1, 2]).unwrap()]).unwrap());
    let grid = Viewport::new(18, 9).unwrap();
    let camera = camera(grid);
    let model = Transform::translation(Direction::new(0.0, 0.0, -4.0)).unwrap();
    let mut renderer = Renderer::new(grid).unwrap();
    let marks = [Glyph::new(b'#').unwrap(), Glyph::new(b'+').unwrap()];
    let mut draw = |order: [usize; 2]| {
        let mut pass = renderer.begin_frame(&camera, Glyph::new(b'.').unwrap());
        for i in order {
            pass.draw_mesh(&meshes[i], &model, RenderMode::Solid, marks[i])
                .unwrap();
        }
        rows(pass.finish().unwrap())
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
