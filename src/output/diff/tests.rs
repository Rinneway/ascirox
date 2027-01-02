use super::*;
use crate::camera::{Camera, Perspective};
use crate::math::{Point, UnitQuat};
use crate::renderer::{Renderer, Viewport};

fn glyphs(text: &[u8]) -> Vec<Glyph> {
    text.iter().map(|&b| Glyph::new(b).unwrap()).collect()
}

fn encode(y: usize, old: &[Glyph], new: &[Glyph]) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut buffer = ByteBuffer::new(&mut bytes);
    write_row(&mut buffer, y, old, new).unwrap();
    buffer.finish().unwrap();
    bytes
}

#[test]
fn cursor_cost_matches_the_encoder_across_decimal_boundaries() {
    let coordinates = [0, 8, 9, 98, 99, 998, 999, 9998, 9999, 32766];
    for y in coordinates {
        for x in coordinates {
            let mut bytes = Vec::new();
            let mut buffer = ByteBuffer::new(&mut bytes);
            write_span(&mut buffer, CellPosition::new(x, y), &[Glyph::SPACE]).unwrap();
            buffer.finish().unwrap();
            assert_eq!(cursor_len(x, y), bytes.len() - 1);
        }
    }
}

#[test]
fn each_changed_byte_maps_to_its_own_column_in_blocks_and_tails() {
    let old = [Glyph::SPACE; 23];
    for width in 1..=old.len() {
        for x in 0..width {
            let mut new = old;
            new[x] = Glyph::new(b'~').unwrap();
            let expected = format!("\x1b[1;{}H~", x + 1);
            assert_eq!(encode(0, &old[..width], &new[..width]), expected.as_bytes());
        }
    }
}

#[test]
fn close_changes_replay_the_gap_and_distant_changes_move_the_cursor() {
    let old = glyphs(b"....................");
    let new = glyphs(b"..#..#...........#..");
    assert_eq!(encode(11, &old, &new), b"\x1b[12;3H#..#\x1b[12;18H#");
    assert!(encode(11, &new, &new).is_empty());
}

#[test]
fn a_tie_favors_one_span_and_uses_one_based_coordinates() {
    let old = glyphs(b"..........");
    // Seven unchanged cells. Column 9 costs six bytes on row 9 and seven on row 10.
    let next = glyphs(b"#.......#.");
    assert_eq!(encode(8, &old, &next), b"\x1b[9;1H#\x1b[9;9H#");
    assert_eq!(encode(9, &old, &next), b"\x1b[10;1H#.......#");
    let shifted = glyphs(b".#.......#");
    assert_eq!(encode(8, &old, &shifted), b"\x1b[9;2H#.......#");
}

#[test]
fn unchanged_rows_are_skipped_and_spaces_erase_old_glyphs() {
    let mut renderer = Renderer::new(Viewport::new(4, 3).unwrap()).unwrap();
    let lens = Perspective::new(1.0, 1.0, 0.1, 10.0).unwrap();
    let camera = Camera::from_pose(Point::new(0.0, 0.0, 0.0), UnitQuat::IDENTITY, lens).unwrap();
    let frame = renderer
        .begin_frame(&camera, Glyph::SPACE)
        .finish()
        .unwrap();
    let old = glyphs(b"   #    ##  ");
    let mut bytes = Vec::new();
    write_changes(&mut bytes, &old, frame).unwrap();
    assert_eq!(bytes, b"\x1b[1;4H \x1b[3;1H  ");
}

#[test]
fn every_short_row_uses_the_minimum_number_of_bytes() {
    // For each prefix, try every possible start of the final span. This
    // independent reference also allows writing unchanged leading cells.
    const WIDTH: usize = 12;
    let old = [Glyph::SPACE; WIDTH];
    let mark = Glyph::new(b'#').unwrap();
    for y in [0, 9] {
        let costs: [usize; WIDTH] =
            std::array::from_fn(|x| format!("\x1b[{};{}H", y + 1, x + 1).len());
        for mask in 0..1_usize << WIDTH {
            let mut new = old;
            let mut best = [0; WIDTH + 1];
            for x in 0..WIDTH {
                if mask & (1 << x) == 0 {
                    best[x + 1] = best[x];
                } else {
                    new[x] = mark;
                    best[x + 1] = (0..=x)
                        .map(|start| best[start] + costs[start] + x + 1 - start)
                        .min()
                        .unwrap();
                }
            }
            assert_eq!(
                encode(y, &old, &new).len(),
                best[WIDTH],
                "row {y}, mask {mask}"
            );
        }
    }
}
