use super::*;

#[test]
fn a_single_cell_starts_blank_and_beyond_the_far_plane() {
    let viewport = Viewport::with_cell_aspect(1, 1, 0.625).unwrap();
    let buffer = Framebuffer::new(viewport).unwrap();
    let frame = buffer.frame();
    assert_eq!(frame.viewport(), viewport);
    assert_eq!((frame.width(), frame.height()), (1, 1));
    assert_eq!(frame.get(0, 0), Some(Glyph::SPACE));
    assert_eq!(frame.glyphs(), &[Glyph::SPACE]);
    assert_eq!(frame.rows().len(), 1);
    assert_eq!(buffer.depths, [f32::INFINITY]);
}

#[test]
fn rows_and_coordinates_use_the_same_top_left_origin() {
    let mut buffer = Framebuffer::new(Viewport::new(3, 2).unwrap()).unwrap();
    let cells = (*b"ABCDEF").map(|byte| Glyph::new(byte).unwrap());
    for (i, glyph) in cells.into_iter().enumerate() {
        assert!(buffer.write_fragment(i % 3, i / 3, 0.5, glyph));
    }
    let frame = buffer.frame();
    assert_eq!(frame.glyphs(), &cells);
    assert_eq!(frame.rows().len(), 2);
    assert!(frame.rows().eq([&cells[..3], &cells[3..]]));
    assert_eq!(frame.get(2, 0), Some(cells[2]));
    assert_eq!(frame.get(0, 1), Some(cells[3]));
    assert_eq!(frame.get(2, 1), Some(cells[5]));
}

#[test]
fn invalid_coordinates_never_wrap_to_another_row_or_overflow() {
    let mut buffer = Framebuffer::new(Viewport::new(3, 2).unwrap()).unwrap();
    let mark = Glyph::new(b'#').unwrap();
    for (x, y) in [(3, 0), (0, 2), (usize::MAX, 1), (1, usize::MAX)] {
        assert_eq!(buffer.frame().get(x, y), None);
        assert!(!buffer.write_fragment(x, y, 0.5, mark));
    }
    assert_eq!(buffer.frame().glyphs(), &[Glyph::SPACE; 6]);
    assert_eq!(buffer.depths, [f32::INFINITY; 6]);
}

#[test]
fn rows_borrow_the_original_storage_even_after_the_view_goes_out_of_scope() {
    let buffer = Framebuffer::new(Viewport::new(3, 2).unwrap()).unwrap();
    let mut rows = {
        let frame = buffer.frame();
        let copy = frame;
        assert!(std::ptr::eq(copy.glyphs(), buffer.glyphs.as_slice()));
        frame.rows()
    };
    assert!(std::ptr::eq(rows.next().unwrap(), &buffer.glyphs[..3]));
    assert!(std::ptr::eq(rows.next().unwrap(), &buffer.glyphs[3..]));
    assert_eq!(rows.next(), None);
}

#[test]
fn clearing_reuses_both_arrays_and_resets_every_cell() {
    let mut buffer = Framebuffer::new(Viewport::new(3, 2).unwrap()).unwrap();
    let glyphs = (buffer.glyphs.as_ptr(), buffer.glyphs.capacity());
    let depths = (buffer.depths.as_ptr(), buffer.depths.capacity());
    let mark = Glyph::new(b'#').unwrap();
    for background in [Glyph::new(b'.').unwrap(), Glyph::SPACE] {
        for i in 0..6 {
            assert!(buffer.write_fragment(i % 3, i / 3, i as f32 / 5.0, mark));
        }
        buffer.clear(background);
        assert_eq!(buffer.frame().glyphs(), &[background; 6]);
        assert_eq!(buffer.depths, [f32::INFINITY; 6]);
        assert_eq!((buffer.glyphs.as_ptr(), buffer.glyphs.capacity()), glyphs);
        assert_eq!((buffer.depths.as_ptr(), buffer.depths.capacity()), depths);
    }
}

#[test]
fn nearer_fragments_win_in_either_order_without_affecting_neighbors() {
    let mut buffer = Framebuffer::new(Viewport::new(2, 2).unwrap()).unwrap();
    let near = Glyph::new(b'N').unwrap();
    let far = Glyph::new(b'F').unwrap();
    assert!(buffer.write_fragment(1, 0, 0.75, far));
    assert!(buffer.write_fragment(1, 0, 0.25, near));
    assert!(buffer.write_fragment(0, 1, 0.25, near));
    assert!(!buffer.write_fragment(0, 1, 0.75, far));
    assert!(buffer.write_fragment(1, 1, 0.75, far));
    assert_eq!(buffer.frame().glyphs(), &[Glyph::SPACE, near, near, far]);
    assert_eq!(buffer.depths, [f32::INFINITY, 0.25, 0.25, 0.75]);
}

#[test]
fn equal_depth_keeps_the_first_glyph_but_one_step_closer_wins() {
    let mut buffer = Framebuffer::new(Viewport::new(1, 1).unwrap()).unwrap();
    let first = Glyph::new(b'A').unwrap();
    let second = Glyph::new(b'B').unwrap();
    assert!(buffer.write_fragment(0, 0, 0.5, first));
    assert!(!buffer.write_fragment(0, 0, 0.5, second));
    assert_eq!(buffer.frame().get(0, 0), Some(first));
    let closer = 0.5_f32.next_down();
    assert!(buffer.write_fragment(0, 0, closer, second));
    assert_eq!(buffer.frame().get(0, 0), Some(second));
    assert_eq!(buffer.depths, [closer]);
}

#[test]
fn both_depth_limits_are_visible_and_clear_reopens_the_far_plane() {
    let mut buffer = Framebuffer::new(Viewport::new(1, 1).unwrap()).unwrap();
    let mark = Glyph::new(b'#').unwrap();
    assert!(buffer.write_fragment(0, 0, 1.0, mark));
    assert!(buffer.write_fragment(0, 0, 0.0, Glyph::SPACE));
    assert!(!buffer.write_fragment(0, 0, -0.0, mark));
    assert!(!buffer.write_fragment(0, 0, 1.0, mark));
    assert_eq!(buffer.frame().get(0, 0), Some(Glyph::SPACE));
    assert_eq!(buffer.depths, [0.0]);
    buffer.clear(Glyph::SPACE);
    assert!(buffer.write_fragment(0, 0, 1.0, mark));
    assert_eq!(buffer.frame().get(0, 0), Some(mark));
    assert_eq!(buffer.depths, [1.0]);
}

#[test]
fn invalid_depths_leave_both_arrays_untouched() {
    let mut buffer = Framebuffer::new(Viewport::new(1, 1).unwrap()).unwrap();
    let mark = Glyph::new(b'#').unwrap();
    for depth in [
        f32::NEG_INFINITY,
        0.0_f32.next_down(),
        1.0_f32.next_up(),
        f32::INFINITY,
        f32::NAN,
    ] {
        assert!(!buffer.write_fragment(0, 0, depth, mark), "{depth}");
        assert_eq!(buffer.frame().get(0, 0), Some(Glyph::SPACE));
        assert_eq!(buffer.depths, [f32::INFINITY]);
    }
}

#[test]
fn reversing_a_wireframe_edge_preserves_every_glyph_and_depth() {
    use crate::math::{ClipPosition, Vec4};
    use crate::renderer::{line::rasterize_line, ndc::NdcPosition};

    let grid = Viewport::new(4, 4).unwrap();
    let mut forward = Framebuffer::new(grid).unwrap();
    let mut reverse = Framebuffer::new(grid).unwrap();
    let mark = Glyph::new(b'#').unwrap();
    // Every corner, center and edge midpoint in the grid, including its perimeter.
    let endpoint = |i: usize, depth| {
        let x = (i % 9) as f32 * 0.25 - 1.0;
        let y = (i / 9) as f32 * 0.25 - 1.0;
        let clip = ClipPosition::new(Vec4::new(x, y, depth, 1.0));
        grid.to_screen(NdcPosition::try_from(clip).unwrap())
    };
    for i in 0..81 {
        for j in 0..81 {
            let a = endpoint(i, 0.1);
            let b = endpoint(j, 0.9);
            forward.clear(Glyph::SPACE);
            reverse.clear(Glyph::SPACE);
            rasterize_line(&mut forward, [a, b], mark);
            rasterize_line(&mut reverse, [b, a], mark);
            assert_eq!(forward.glyphs, reverse.glyphs, "{a:?} to {b:?}");
            assert_eq!(forward.depths, reverse.depths, "{a:?} to {b:?}");
        }
    }
}

#[test]
fn cell_count_and_depth_byte_overflow_are_rejected_before_allocation() {
    let too_many_depths = isize::MAX as usize / size_of::<f32>() + 1;
    for (width, height) in [(usize::MAX, 2), (too_many_depths, 1)] {
        let viewport = Viewport::new(width, height).unwrap();
        assert_eq!(
            Framebuffer::new(viewport).err(),
            Some(FramebufferError::SizeOverflow)
        );
    }
}
