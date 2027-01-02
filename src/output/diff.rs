use std::io::{self, Write};
use std::ops::Range;

use super::CellPosition;
use super::ansi::write_span;
use super::buffer::ByteBuffer;
use crate::renderer::{Frame, Glyph};

const MIN_CURSOR_LEN: usize = b"\x1b[1;1H".len();

#[cfg(test)]
mod tests;

// The previous frame has the same validated dimensions as the new frame.
pub(super) fn write_changes(
    output: &mut Vec<u8>,
    previous: &[Glyph],
    frame: Frame<'_>,
) -> io::Result<()> {
    debug_assert_eq!(previous.len(), frame.glyphs().len());
    let mut buffer = ByteBuffer::new(output);
    let old_rows = previous.chunks_exact(frame.width());
    for (y, (old, new)) in old_rows.zip(frame.rows()).enumerate() {
        write_row(&mut buffer, y, old, new)?;
    }
    buffer.finish()
}

fn write_row<W: Write + ?Sized>(
    buffer: &mut ByteBuffer<'_, W>,
    y: usize,
    old: &[Glyph],
    new: &[Glyph],
) -> io::Result<()> {
    let mut changes = changed_spans(old, new);
    let Some(mut span) = changes.next() else {
        return Ok(());
    };
    for next in changes {
        // Each unchanged glyph costs one byte. On a tie, avoid a cursor move.
        let gap = next.start - span.end;
        if gap > MIN_CURSOR_LEN && gap > cursor_len(next.start, y) {
            write_span(buffer, CellPosition::new(span.start, y), &new[span])?;
            span = next;
        } else {
            span.end = next.end;
        }
    }
    write_span(buffer, CellPosition::new(span.start, y), &new[span])
}

fn changed_spans(old: &[Glyph], new: &[Glyph]) -> impl Iterator<Item = Range<usize>> {
    // Two changes in eight cells have at most six unchanged cells between
    // them. Even the shortest cursor move costs that much, so we can merge
    // the whole block from its first difference to its last.
    const BLOCK: usize = 8;
    const _: () = assert!(BLOCK - 2 <= MIN_CURSOR_LEN);
    let (old_blocks, old_tail) = old.as_chunks::<BLOCK>();
    let (new_blocks, new_tail) = new.as_chunks::<BLOCK>();
    let blocks = old_blocks
        .iter()
        .zip(new_blocks)
        .enumerate()
        .filter_map(|(i, (a, b))| {
            // Little-endian order puts the leftmost glyph in the lowest byte on every CPU.
            let bits = u64::from_le_bytes(a.map(Glyph::as_byte))
                ^ u64::from_le_bytes(b.map(Glyph::as_byte));
            (bits != 0).then(|| {
                let x = i * BLOCK;
                let first = bits.trailing_zeros() as usize / 8;
                let end = BLOCK - bits.leading_zeros() as usize / 8;
                x + first..x + end
            })
        });
    let offset = old_blocks.len() * BLOCK;
    let tail = old_tail
        .iter()
        .zip(new_tail)
        .enumerate()
        .filter_map(move |(i, (a, b))| {
            let x = offset + i;
            (a != b).then_some(x..x + 1)
        });
    blocks.chain(tail)
}

fn cursor_len(x: usize, y: usize) -> usize {
    // The shortest command includes the first digit of each one-based coordinate.
    MIN_CURSOR_LEN + (x + 1).ilog10() as usize + (y + 1).ilog10() as usize
}
