use super::ansi::MAX_COORDINATE;

/// Returns the largest `(width, height)` for a frame at the top left of the terminal.
///
/// Leave the last column unused to avoid line wrapping and reserve
/// `reserved_rows` at the bottom for captions or status lines. Each frame
/// dimension is capped at the ANSI coordinate limit of 32,767.
/// Returns `None` if no complete cell fits.
///
/// Pass the result of [`terminal_size`](super::terminal_size) or a known
/// `(columns, rows)` pair. This function performs no I/O.
///
/// ```rust
/// use ascirox::output::available_frame_size;
///
/// assert_eq!(available_frame_size((121, 41), 1), Some((120, 40)));
/// assert_eq!(available_frame_size((80, 24), 0), Some((79, 24)));
/// assert_eq!(available_frame_size((80, 1), 1), None);
/// ```
pub fn available_frame_size(
    (columns, rows): (usize, usize),
    reserved_rows: usize,
) -> Option<(usize, usize)> {
    let width = columns.checked_sub(1)?.min(MAX_COORDINATE);
    let height = rows.checked_sub(reserved_rows)?.min(MAX_COORDINATE);
    (width > 0 && height > 0).then_some((width, height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_drawable_cell_is_enough() {
        assert_eq!(available_frame_size((2, 1), 0), Some((1, 1)));
        assert_eq!(available_frame_size((2, 4), 3), Some((1, 1)));
        assert_eq!(available_frame_size((80, 24), 3), Some((79, 21)));
    }

    #[test]
    fn empty_or_overcommitted_grids_have_no_frame() {
        for size in [(0, 0), (0, 24), (1, 24), (80, 0)] {
            assert_eq!(available_frame_size(size, 0), None);
        }
        for reserved in [24, 25, usize::MAX] {
            assert_eq!(available_frame_size((80, 24), reserved), None);
        }
    }

    #[test]
    fn each_axis_is_capped_after_reserving_physical_space() {
        assert_eq!(
            available_frame_size((32768, 32768), 1),
            Some((32767, 32767))
        );
        assert_eq!(available_frame_size((usize::MAX, 4), 1), Some((32767, 3)));
        assert_eq!(available_frame_size((4, usize::MAX), 1), Some((3, 32767)));
        assert_eq!(
            available_frame_size((2, usize::MAX), usize::MAX - 1),
            Some((1, 1))
        );
    }
}
