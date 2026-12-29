use super::*;
use crate::renderer::Viewport;
use crate::renderer::test_support::{point, rows};

#[test]
fn sample_bounds_include_centers_and_stop_at_the_grid_limit() {
    assert_eq!(sample_range([1.5, 3.5, 2.0], 5), 1..4);
    assert_eq!(
        sample_range([1.5_f64.next_up(), 3.5_f64.next_down(), 2.0], 5),
        2..3
    );
    assert_eq!(sample_range([0.0, 0.25, 0.4], 5), 0..0);
    assert_eq!(sample_range([3.9, 3.7, 4.1], 5), 4..4);
    assert_eq!(sample_range([5.0, 0.0, 2.5], 5), 0..5);
}

#[test]
fn reversed_edges_agree_on_the_boundary_and_assign_it_to_one_side() {
    let grid = Viewport::new(4, 4).unwrap();
    let p = |x, y| point(grid, x, y, 0.5);
    for (a, b, inclusive) in [
        (p(0.25, 1.5), p(2.75, 1.5), true),
        (p(1.5, 2.75), p(1.5, 0.25), true),
        (p(0.25, 0.25), p(2.75, 2.75), false),
        (p(0.25, 2.75), p(2.75, 0.25), true),
    ] {
        let forward = Edge::new(a, b);
        let reverse = Edge::new(b, a);
        // The viewport center is (2, 2) in top-left coordinates.
        assert_eq!(forward.evaluate(-0.5, -0.5), 0.0);
        assert_eq!(forward.accepts(0.0), inclusive);
        assert_eq!(reverse.accepts(0.0), !inclusive);
        for (x, y) in [(0.5, 1.5), (1.5, 1.5), (2.5, 0.5)] {
            let left = forward.evaluate(x - 2.0, y - 2.0);
            let right = reverse.evaluate(x - 2.0, y - 2.0);
            assert_eq!(left, -right);
            assert_ne!(forward.accepts(left), reverse.accepts(right));
        }
    }
}

#[test]
fn shared_diagonal_has_no_gaps_or_double_coverage_before_depth_testing() {
    let grid = Viewport::new(6, 6).unwrap();
    let p = |x, y| point(grid, x, y, 0.5);
    let [a, b, c, d] = [p(0.0, 0.0), p(6.0, 0.0), p(0.0, 6.0), p(6.0, 6.0)];
    let mut first = Framebuffer::new(grid).unwrap();
    let mut second = Framebuffer::new(grid).unwrap();
    let mark_a = Glyph::new(b'A').unwrap();
    let mark_b = Glyph::new(b'B').unwrap();

    // Independent buffers expose overlaps that a strict depth test would hide.
    rasterize_triangle(&mut first, [a, b, c], mark_a);
    rasterize_triangle(&mut second, [b, d, c], mark_b);
    for y in 0..6 {
        for x in 0..6 {
            assert_eq!(first.frame().get(x, y) == Some(mark_a), x + y < 5);
            assert_eq!(second.frame().get(x, y) == Some(mark_b), x + y >= 5);
        }
    }
    rasterize_triangle(&mut first, [b, d, c], mark_b);
    rasterize_triangle(&mut second, [a, b, c], mark_a);
    assert_eq!(first.frame().glyphs(), second.frame().glyphs());
    assert_eq!(
        rows(&first),
        ["AAAAAB", "AAAABB", "AAABBB", "AABBBB", "ABBBBB", "BBBBBB"]
    );
}

#[test]
fn a_rectangle_on_cell_centers_includes_only_its_top_and_left_edges() {
    let grid = Viewport::new(4, 4).unwrap();
    let p = |x, y| point(grid, x, y, 1.0);
    let [a, b, c, d] = [p(0.5, 0.5), p(3.5, 0.5), p(0.5, 3.5), p(3.5, 3.5)];
    let mut buffer = Framebuffer::new(grid).unwrap();
    for vertices in [[a, b, d], [c, d, a]] {
        rasterize_triangle(&mut buffer, vertices, Glyph::new(b'#').unwrap());
    }
    assert_eq!(rows(&buffer), ["### ", "### ", "### ", "    "]);
}

#[test]
fn all_six_vertex_orders_preserve_coverage_and_interpolated_depth() {
    let grid = Viewport::new(6, 6).unwrap();
    let a = point(grid, 0.0, 0.0, 0.25);
    let b = point(grid, 6.0, 0.0, 0.75);
    let c = point(grid, 0.0, 6.0, 1.0);
    let mark = Glyph::new(b'#').unwrap();
    let mut buffer = Framebuffer::new(grid).unwrap();
    for vertices in [
        [a, b, c],
        [a, c, b],
        [b, a, c],
        [b, c, a],
        [c, a, b],
        [c, b, a],
    ] {
        buffer.clear(Glyph::SPACE);
        rasterize_triangle(&mut buffer, vertices, mark);
        for y in 0..6 {
            for x in 0..6 {
                if x + y >= 5 {
                    assert_eq!(buffer.frame().get(x, y), Some(Glyph::SPACE));
                    continue;
                }
                // This plane rises by 0.5 across six columns and 0.75 down six rows.
                let px = x as f64 + 0.5;
                let py = y as f64 + 0.5;
                let depth = (0.25 + (0.5 * px + 0.75 * py) / 6.0) as f32;
                assert_eq!(buffer.frame().get(x, y), Some(mark));
                assert!(!buffer.write_fragment(x, y, depth, Glyph::SPACE));
                assert!(buffer.write_fragment(x, y, depth.next_down(), Glyph::SPACE));
            }
        }
    }
}

#[test]
fn collapsed_and_unsampled_triangles_leave_the_buffer_untouched() {
    let grid = Viewport::new(4, 4).unwrap();
    let p = |x, y| point(grid, x, y, 0.0);
    let mut buffer = Framebuffer::new(grid).unwrap();
    let mark = Glyph::new(b'#').unwrap();
    for vertices in [
        [p(0.5, 0.5); 3],
        [p(0.0, 0.0), p(1.5, 1.5), p(4.0, 4.0)],
        [p(0.0, 0.0), p(0.25, 0.0), p(0.0, 0.25)],
        [p(1.0, 0.0), p(1.25, 4.0), p(1.0, 4.0)],
    ] {
        rasterize_triangle(&mut buffer, vertices, mark);
    }
    assert_eq!(buffer.frame().glyphs(), &[Glyph::SPACE; 16]);
    for y in 0..4 {
        for x in 0..4 {
            assert!(buffer.write_fragment(x, y, 1.0, mark));
        }
    }
}

#[test]
fn a_tiny_nonzero_triangle_can_cover_one_center_on_the_near_plane() {
    let grid = Viewport::new(1, 1).unwrap();
    let p = |x, y| point(grid, x, y, 0.0);
    let lo = 0.5_f32.next_down();
    let hi = 0.5_f32.next_up();
    let mut buffer = Framebuffer::new(grid).unwrap();
    let mark = Glyph::new(b'#').unwrap();
    rasterize_triangle(&mut buffer, [p(lo, lo), p(hi, lo), p(0.5, hi)], mark);
    assert_eq!(buffer.frame().get(0, 0), Some(mark));
    assert!(!buffer.write_fragment(0, 0, 0.0, Glyph::SPACE));
}
