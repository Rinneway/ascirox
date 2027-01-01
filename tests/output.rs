use std::f32::consts::FRAC_PI_2;
use std::io::{self, ErrorKind, Write};

use ascirox::camera::{Camera, Perspective};
use ascirox::math::{Direction, Point, Point3, Transform, UnitQuat};
use ascirox::mesh::{Mesh, Triangle};
use ascirox::output::{terminal_size, write_frame};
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
fn rows_keep_their_order_and_all_spaces_including_blank_lines() {
    let mut renderer = Renderer::new(Viewport::new(5, 3).unwrap()).unwrap();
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
    let mut pass = renderer.begin_frame(&camera(), Glyph::SPACE);
    pass.draw_mesh(&mesh, &model, RenderMode::Solid, Glyph::new(b'#').unwrap())
        .unwrap();
    let frame = pass.finish().unwrap();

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
    let mut bytes = [0; 2];
    let error =
        write_frame(&mut bytes.as_mut_slice(), background(&mut renderer, b'*')).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::WriteZero);
    assert_eq!(&bytes, b"**");
}
