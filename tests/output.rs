use std::f32::consts::FRAC_PI_2;
use std::io::{self, ErrorKind, Write};

use ascirox::camera::{Camera, Perspective};
use ascirox::math::{Direction, Point, Point3, Transform, UnitQuat};
use ascirox::mesh::{Mesh, Triangle};
use ascirox::output::{
    CellPosition, Terminal, available_frame_size, terminal_size, write_ansi_frame, write_frame,
};
use ascirox::renderer::{Frame, Glyph, RenderMode, Renderer, Viewport};

fn camera() -> Camera<Perspective> {
    let lens = Perspective::new(FRAC_PI_2, 1.0, 0.1, 10.0).unwrap();
    Camera::from_pose(Point::new(0.0, 0.0, 0.0), UnitQuat::IDENTITY, lens).unwrap()
}

fn background(renderer: &mut Renderer, byte: u8) -> Frame<'_> {
    renderer
        .begin_frame(&camera(), Glyph::new(byte).unwrap())
        .finish()
        .unwrap()
}

#[test]
fn terminal_size_uses_standard_output() {
    use std::io::IsTerminal;

    if !cfg!(any(target_os = "windows", target_os = "linux")) {
        assert_eq!(terminal_size().unwrap_err().kind(), ErrorKind::Unsupported);
    } else if !io::stdout().is_terminal() {
        assert!(terminal_size().unwrap_err().raw_os_error().is_some());
    } else {
        // A newly attached pseudoterminal can report a zero-sized grid.
        match terminal_size() {
            Ok((columns, rows)) => assert!(columns > 0 && rows > 0),
            Err(error) => assert_eq!(error.kind(), ErrorKind::InvalidData),
        }
    }
}

#[test]
fn terminal_clears_automatically_when_the_frame_dimensions_change() {
    let mut renderer = Renderer::new(Viewport::new(2, 2).unwrap()).unwrap();
    let mut bytes = Vec::new();
    let output: &mut dyn Write = &mut bytes;
    let mut session = Terminal::enter(output).unwrap();
    session.present(background(&mut renderer, b'#')).unwrap();
    session.present(background(&mut renderer, b' ')).unwrap();
    for (width, height) in [(1, 2), (1, 1), (3, 1)] {
        renderer
            .resize(Viewport::new(width, height).unwrap())
            .unwrap();
        session.present(background(&mut renderer, b'+')).unwrap();
    }
    session.finish().unwrap();
    assert_eq!(
        bytes,
        b"\x1b[?1049h\x1b[?25l\x1b[2J\x1b[H\
          \x1b[1;1H##\x1b[2;1H##\
          \x1b[1;1H  \x1b[2;1H  \
          \x1b[2J\x1b[1;1H+\x1b[2;1H+\
          \x1b[2J\x1b[1;1H+\
          \x1b[2J\x1b[1;1H+++\
          \x1b[?25h\x1b[?1049l"
    );
}

fn triangle_frame<'a>(renderer: &'a mut Renderer, camera: &Camera<Perspective>) -> Frame<'a> {
    let mesh = Mesh::new(
        vec![
            Point3::new(-0.25, 0.9, 0.0),
            Point3::new(-0.7, -0.9, 0.0),
            Point3::new(0.65, -0.9, 0.0),
        ],
        vec![Triangle::new([0, 1, 2]).unwrap()],
    )
    .unwrap();
    let model = Transform::translation(Direction::new(0.0, 0.0, -1.0)).unwrap();
    let mut pass = renderer.begin_frame(camera, Glyph::SPACE);
    pass.draw_mesh(&mesh, &model, RenderMode::Solid, Glyph::new(b'#').unwrap())
        .unwrap();
    pass.finish().unwrap()
}

#[test]
fn terminal_updates_only_changed_spans_and_erases_them_with_spaces() {
    let mut renderer = Renderer::new(Viewport::new(5, 3).unwrap()).unwrap();
    let mut bytes = Vec::new();
    let mut session = Terminal::enter(&mut bytes).unwrap();
    session.present(background(&mut renderer, b' ')).unwrap();
    session
        .present(triangle_frame(&mut renderer, &camera()))
        .unwrap();
    session
        .present(triangle_frame(&mut renderer, &camera()))
        .unwrap();
    session.present(background(&mut renderer, b' ')).unwrap();
    session.finish().unwrap();
    assert_eq!(
        bytes,
        b"\x1b[?1049h\x1b[?25l\x1b[2J\x1b[H\
          \x1b[1;1H     \x1b[2;1H     \x1b[3;1H     \
          \x1b[2;2H##\x1b[3;2H###\
          \x1b[2;2H  \x1b[3;2H   \
          \x1b[?25h\x1b[?1049l"
    );
}

#[test]
fn changing_shape_with_the_same_cells_still_clears_and_redraws() {
    let mut renderer = Renderer::new(Viewport::new(3, 2).unwrap()).unwrap();
    let mut bytes = Vec::new();
    let mut session = Terminal::enter(&mut bytes).unwrap();
    session.present(background(&mut renderer, b'#')).unwrap();
    renderer.resize(Viewport::new(2, 3).unwrap()).unwrap();
    session.present(background(&mut renderer, b'#')).unwrap();
    session.finish().unwrap();
    assert!(bytes.ends_with(b"\x1b[2J\x1b[1;1H##\x1b[2;1H##\x1b[3;1H##\x1b[?25h\x1b[?1049l"));
}

#[test]
fn a_skipped_resize_clears_on_return_and_a_wider_grid_preserves_the_triangle() {
    // Five columns of these cells are as wide as three rows are tall.
    let grid = Viewport::with_cell_aspect(5, 3, 0.6).unwrap();
    let mut renderer = Renderer::new(grid).unwrap();
    let mut camera = camera();
    let mut bytes = Vec::new();
    let mut terminal = Terminal::enter(&mut bytes).unwrap();

    for size in [(6, 4), (1, 4), (6, 1), (6, 4), (10, 4)] {
        let Some((width, height)) = available_frame_size(size, 1) else {
            terminal.invalidate();
            continue;
        };
        let current = renderer.viewport();
        if (width, height) != (current.width(), current.height()) {
            let next = Viewport::with_cell_aspect(width, height, current.cell_aspect()).unwrap();
            let lens = Perspective::new(FRAC_PI_2, next.aspect_ratio(), 0.1, 10.0).unwrap();
            let updated = camera.with_lens(lens).unwrap();
            renderer.resize(next).unwrap();
            camera = updated;
        }
        terminal
            .present(triangle_frame(&mut renderer, &camera))
            .unwrap();
    }
    terminal.finish().unwrap();

    assert_eq!(
        bytes,
        b"\x1b[?1049h\x1b[?25l\x1b[2J\x1b[H\
          \x1b[1;1H     \x1b[2;1H ##  \x1b[3;1H ### \
          \x1b[2J\x1b[1;1H     \x1b[2;1H ##  \x1b[3;1H ### \
          \x1b[2J\x1b[1;1H         \x1b[2;1H   ##    \x1b[3;1H   ###   \
          \x1b[?25h\x1b[?1049l"
    );
}

#[test]
fn rows_keep_their_order_and_all_spaces_including_blank_lines() {
    let mut renderer = Renderer::new(Viewport::new(5, 3).unwrap()).unwrap();
    let frame = triangle_frame(&mut renderer, &camera());
    let mut output = b"before\n".to_vec();
    write_frame(&mut output, frame).unwrap();
    write_frame(&mut output, frame).unwrap();
    assert_eq!(
        output,
        b"before\n     \n ##  \n ### \n     \n ##  \n ### \n"
    );
}

#[test]
fn single_cells_preserve_every_printable_ascii_byte() {
    let mut renderer = Renderer::new(Viewport::new(1, 1).unwrap()).unwrap();
    for byte in b' '..=b'~' {
        let mut output = Vec::new();
        write_frame(&mut output, background(&mut renderer, byte)).unwrap();
        assert_eq!(output, [byte, b'\n']);
    }
}

#[test]
fn line_feeds_can_fall_before_on_or_after_a_buffer_boundary() {
    for width in [4094, 4095, 4096, 8193] {
        let mut renderer = Renderer::new(Viewport::new(width, 3).unwrap()).unwrap();
        let mut output = Vec::new();
        write_frame(&mut output, background(&mut renderer, b'x')).unwrap();
        let row = "x".repeat(width) + "\n";
        assert_eq!(output, row.repeat(3).as_bytes(), "width {width}");
    }
}

struct ShortWriter {
    interrupted: bool,
    bytes: Vec<u8>,
    limit: usize,
}

impl Write for ShortWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if !self.interrupted {
            self.interrupted = true;
            return Err(ErrorKind::Interrupted.into());
        }
        if self.bytes.len() == self.limit {
            return Err(ErrorKind::BrokenPipe.into());
        }
        let count = buf.len().min(2).min(self.limit - self.bytes.len());
        self.bytes.extend_from_slice(&buf[..count]);
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        panic!("flushing belongs to the caller")
    }
}

#[test]
fn a_dynamic_writer_can_interrupt_and_accept_partial_writes_without_flushing() {
    let mut renderer = Renderer::new(Viewport::new(4, 2).unwrap()).unwrap();
    let mut writer = ShortWriter {
        interrupted: false,
        bytes: Vec::new(),
        limit: usize::MAX,
    };
    let output: &mut dyn Write = &mut writer;
    write_frame(output, background(&mut renderer, b'+')).unwrap();
    assert_eq!(writer.bytes, b"++++\n++++\n");
}

#[test]
fn a_failed_write_preserves_the_error_and_the_written_prefix() {
    let mut renderer = Renderer::new(Viewport::new(4, 2).unwrap()).unwrap();
    let mut writer = ShortWriter {
        interrupted: false,
        bytes: Vec::new(),
        limit: 6,
    };
    let error = write_frame(&mut writer, background(&mut renderer, b'+')).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::BrokenPipe);
    assert_eq!(writer.bytes, b"++++\n+");
}

#[test]
fn a_full_destination_cannot_silently_truncate_a_frame() {
    let mut renderer = Renderer::new(Viewport::new(2, 1).unwrap()).unwrap();
    let frame = background(&mut renderer, b'*');
    let mut bytes = [0; 2];
    let error = write_frame(&mut bytes.as_mut_slice(), frame).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::WriteZero);
    assert_eq!(&bytes, b"**");

    let mut command = [0; 6];
    let error =
        write_ansi_frame(&mut command.as_mut_slice(), frame, CellPosition::new(0, 0)).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::WriteZero);
    assert_eq!(&command, b"\x1b[1;1H");
}

#[test]
fn ansi_positions_each_row_and_preserves_every_space_without_newlines() {
    let mut renderer = Renderer::new(Viewport::new(5, 3).unwrap()).unwrap();
    let frame = triangle_frame(&mut renderer, &camera());
    let mut bytes = b"before".to_vec();
    write_ansi_frame(&mut bytes, frame, CellPosition::new(10, 5)).unwrap();
    assert_eq!(
        bytes,
        b"before\x1b[6;11H     \x1b[7;11H ##  \x1b[8;11H ### "
    );
}

#[test]
fn ansi_single_cell_includes_both_coordinate_limits() {
    let mut renderer = Renderer::new(Viewport::new(1, 1).unwrap()).unwrap();
    let frame = background(&mut renderer, b'~');
    let mut bytes = Vec::new();
    write_ansi_frame(&mut bytes, frame, CellPosition::new(0, 0)).unwrap();
    write_ansi_frame(&mut bytes, frame, CellPosition::new(32766, 32766)).unwrap();
    assert_eq!(bytes, b"\x1b[1;1H~\x1b[32767;32767H~");
}

#[test]
fn ansi_checks_the_whole_rectangle_before_writing() {
    let mut renderer = Renderer::new(Viewport::new(3, 2).unwrap()).unwrap();
    let frame = background(&mut renderer, b'x');
    let mut bytes = Vec::new();
    write_ansi_frame(&mut bytes, frame, CellPosition::new(32764, 32765)).unwrap();
    assert_eq!(bytes, b"\x1b[32766;32765Hxxx\x1b[32767;32765Hxxx");

    for (x, y) in [(32765, 0), (0, 32766), (usize::MAX, 0), (0, usize::MAX)] {
        let error = write_ansi_frame(&mut bytes, frame, CellPosition { x, y }).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidInput);
        assert_eq!(bytes, b"\x1b[32766;32765Hxxx\x1b[32767;32765Hxxx");
    }
}

#[test]
fn ansi_rejects_oversized_frames_even_at_the_origin() {
    for (width, height) in [(32768, 1), (1, 32768)] {
        let mut renderer = Renderer::new(Viewport::new(width, height).unwrap()).unwrap();
        let mut bytes = Vec::new();
        let frame = background(&mut renderer, b'#');
        let error = write_ansi_frame(&mut bytes, frame, CellPosition::new(0, 0)).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidInput);
        assert!(bytes.is_empty());
    }
}

#[test]
fn ansi_keeps_commands_and_glyphs_intact_across_buffer_boundaries() {
    // At width 4088 the second cursor sequence straddles the 4096-byte boundary.
    for (width, height) in [(100, 40), (4088, 2), (4090, 1), (8193, 3)] {
        let mut renderer = Renderer::new(Viewport::new(width, height).unwrap()).unwrap();
        let mut bytes = Vec::new();
        let frame = background(&mut renderer, b'@');
        write_ansi_frame(&mut bytes, frame, CellPosition::new(0, 0)).unwrap();
        let glyphs = "@".repeat(width);
        let expected: String = (1..=height)
            .map(|row| format!("\x1b[{row};1H{glyphs}"))
            .collect();
        assert_eq!(bytes, expected.as_bytes());
    }
}

#[test]
fn ansi_retries_short_writes_and_propagates_failures_inside_a_command() {
    let mut renderer = Renderer::new(Viewport::new(2, 2).unwrap()).unwrap();
    let frame = background(&mut renderer, b'*');
    let origin = CellPosition::new(1, 2);
    let mut writer = ShortWriter {
        interrupted: false,
        bytes: Vec::new(),
        limit: usize::MAX,
    };
    let output: &mut dyn Write = &mut writer;
    write_ansi_frame(output, frame, origin).unwrap();
    assert_eq!(writer.bytes, b"\x1b[3;2H**\x1b[4;2H**");

    writer.bytes.clear();
    writer.limit = 10;
    let error = write_ansi_frame(&mut writer, frame, origin).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::BrokenPipe);
    assert_eq!(writer.bytes, b"\x1b[3;2H**\x1b[");
}
