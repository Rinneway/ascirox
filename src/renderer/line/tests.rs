use super::*;
use crate::math::{ClipPosition, Vec4};
use crate::renderer::{Viewport, ndc::NdcPosition};

fn point(grid: Viewport, x: f32, y: f32, depth: f32) -> ScreenPosition {
    let clip = ClipPosition::new(Vec4::new(
        2.0 * x / grid.width() as f32 - 1.0,
        1.0 - 2.0 * y / grid.height() as f32,
        depth,
        1.0,
    ));
    grid.to_screen(NdcPosition::try_from(clip).unwrap())
}

fn rows(buffer: &Framebuffer) -> Vec<String> {
    buffer
        .frame()
        .rows()
        .map(|row| row.iter().map(|g| g.as_char()).collect())
        .collect()
}

#[test]
fn half_a_cell_changes_coverage_even_when_endpoint_cells_match() {
    let grid = Viewport::new(8, 4).unwrap();
    let mut buffer = Framebuffer::new(grid).unwrap();
    for (y, expected) in [
        (0.75, ["#.......", ".##.....", "...##...", ".....##."]),
        (0.25, ["##......", "..##....", "....##..", "......#."]),
    ] {
        buffer.clear(Glyph::new(b'.').unwrap());
        let edge = [point(grid, 0.5, y, 0.0), point(grid, 6.5, y + 3.0, 1.0)];
        rasterize_line(&mut buffer, edge, Glyph::new(b'#').unwrap());
        assert_eq!(rows(&buffer), expected);
    }
}

#[test]
fn the_four_clip_boundaries_draw_a_closed_border() {
    let grid = Viewport::new(5, 3).unwrap();
    let mut buffer = Framebuffer::new(grid).unwrap();
    let [a, b, c, d] =
        [(0.0, 0.0), (5.0, 0.0), (5.0, 3.0), (0.0, 3.0)].map(|(x, y)| point(grid, x, y, 1.0));
    for edge in [[a, b], [b, c], [c, d], [d, a]] {
        rasterize_line(&mut buffer, edge, Glyph::new(b'#').unwrap());
    }
    assert_eq!(rows(&buffer), ["#####", "#   #", "#####"]);
}

#[test]
fn fractional_spans_round_the_step_count_up_on_the_steep_axis() {
    let grid = Viewport::new(2, 4).unwrap();
    let mut buffer = Framebuffer::new(grid).unwrap();
    let edge = [point(grid, 0.5, 0.875, 0.0), point(grid, 1.5, 3.125, 1.0)];
    rasterize_line(&mut buffer, edge, Glyph::new(b'#').unwrap());
    assert_eq!(rows(&buffer), ["# ", "# ", " #", " #"]);
}

#[test]
fn integer_crossings_do_not_skip_a_column_due_to_early_division() {
    // (15.0 / 22.0) * 22.0 rounds just below 15 in f64.
    let grid = Viewport::new(32, 1).unwrap();
    let mut buffer = Framebuffer::new(grid).unwrap();
    let edge = [point(grid, 0.0, 0.5, 0.0), point(grid, 22.0, 0.5, 1.0)];
    let mark = Glyph::new(b'#').unwrap();
    rasterize_line(&mut buffer, edge, mark);
    assert_eq!(&buffer.frame().glyphs()[..23], &[mark; 23]);
    assert_eq!(&buffer.frame().glyphs()[23..], &[Glyph::SPACE; 9]);
}

#[test]
fn depth_is_linear_in_screen_space_including_the_endpoints() {
    let grid = Viewport::new(8, 1).unwrap();
    let mut buffer = Framebuffer::new(grid).unwrap();
    let edge = [point(grid, 0.5, 0.5, 0.625), point(grid, 4.5, 0.5, 0.9375)];
    rasterize_line(&mut buffer, edge, Glyph::new(b'#').unwrap());
    for (x, depth) in [0.625, 0.703125, 0.78125, 0.859375, 0.9375]
        .into_iter()
        .enumerate()
    {
        assert!(!buffer.write_fragment(x, 0, depth, Glyph::SPACE));
        assert!(buffer.write_fragment(x, 0, depth.next_down(), Glyph::SPACE));
    }
}

#[test]
fn a_point_or_a_short_edge_in_one_cell_keeps_the_nearer_endpoint() {
    let grid = Viewport::new(1, 1).unwrap();
    let mut buffer = Framebuffer::new(grid).unwrap();
    let far = point(grid, 0.75, 0.75, 0.875);
    for xy in [0.75, 0.25] {
        let near = point(grid, xy, xy, 0.125);
        for edge in [[near, far], [far, near]] {
            buffer.clear(Glyph::SPACE);
            rasterize_line(&mut buffer, edge, Glyph::new(b'#').unwrap());
            assert!(!buffer.write_fragment(0, 0, 0.125, Glyph::SPACE));
            assert!(buffer.write_fragment(0, 0, 0.125_f32.next_down(), Glyph::SPACE));
        }
    }
}

#[test]
fn crossing_lines_use_the_depth_at_the_intersection_in_either_draw_order() {
    let grid = Viewport::new(4, 4).unwrap();
    let mut buffer = Framebuffer::new(grid).unwrap();
    let diagonal = [point(grid, 0.5, 3.5, 0.5), point(grid, 3.5, 0.5, 0.5)];
    let across = [point(grid, 0.5, 1.5, 1.0), point(grid, 3.5, 1.5, 0.0)];
    let a = (diagonal, Glyph::new(b'/').unwrap());
    let b = (across, Glyph::new(b'-').unwrap());
    for lines in [[a, b], [b, a]] {
        buffer.clear(Glyph::SPACE);
        for (edge, glyph) in lines {
            rasterize_line(&mut buffer, edge, glyph);
        }
        assert_eq!(rows(&buffer), ["   /", "----", " /  ", "/   "]);
    }
}
