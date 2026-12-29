//! Draw three cubes from one square mesh and print a single ASCII frame.

use std::error::Error;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use std::io::{self, Write};

use ascirox::camera::{Camera, Perspective};
use ascirox::math::{Direction, LocalSpace, Point, Point3, Transform, UnitQuat, Vec3, WorldSpace};
use ascirox::mesh::{Mesh, Triangle};
use ascirox::renderer::{Glyph, RenderMode, Renderer, Viewport};

fn main() -> Result<(), Box<dyn Error>> {
    let grid = Viewport::new(76, 24)?;
    let lens = Perspective::new(FRAC_PI_4, grid.aspect_ratio(), 0.1, 50.0)?;
    let camera = Camera::from_pose(Point::new(0.0, 0.0, 0.0), UnitQuat::IDENTITY, lens)?;
    let mut renderer = Renderer::new(grid)?;

    // Rotate the front square about the cube's center to form its six faces.
    let square = Mesh::new(
        vec![
            Point3::new(-1.0, -1.0, 1.0),
            Point3::new(1.0, -1.0, 1.0),
            Point3::new(1.0, 1.0, 1.0),
            Point3::new(-1.0, 1.0, 1.0),
        ],
        vec![Triangle::new([0, 1, 2])?, Triangle::new([0, 2, 3])?],
    )?;
    let pairs = [
        [UnitQuat::IDENTITY, UnitQuat::rotation_y(PI).unwrap()],
        [
            UnitQuat::rotation_y(FRAC_PI_2).unwrap(),
            UnitQuat::rotation_y(-FRAC_PI_2).unwrap(),
        ],
        [
            UnitQuat::rotation_x(-FRAC_PI_2).unwrap(),
            UnitQuat::rotation_x(FRAC_PI_2).unwrap(),
        ],
    ];

    let mut pass = renderer.begin_frame(&camera, Glyph::SPACE);
    // Submit the foreground cube first to demonstrate depth testing across draws.
    for (x, y, z, size, yaw, mode, shades) in [
        (0.0, -0.76, -4.5, 0.47, 0.6, RenderMode::Solid, *b"@%="),
        (-2.0, 0.36, -7.0, 1.27, -0.48, RenderMode::Solid, *b"#+:"),
        (2.1, 0.45, -6.5, 1.05, 0.6, RenderMode::Wireframe, *b"***"),
    ] {
        let cube = Transform::<LocalSpace, WorldSpace>::from_trs(
            Direction::new(x, y, z),
            UnitQuat::rotation_x(0.52).unwrap() * UnitQuat::rotation_y(yaw).unwrap(),
            Vec3::new(size, size, size),
        )
        .unwrap();
        for (rotations, shade) in pairs.into_iter().zip(shades) {
            let glyph = Glyph::new(shade)?;
            for rotation in rotations {
                let face = cube * Transform::<LocalSpace, LocalSpace>::rotation(rotation);
                pass.draw_mesh(&square, &face, mode, glyph)?;
            }
        }
    }

    let frame = pass.finish()?;
    let mut output = io::BufWriter::new(io::stdout().lock());
    for row in frame.rows() {
        for glyph in row {
            output.write_all(&[glyph.as_byte()])?;
        }
        writeln!(output)?;
    }
    output.flush()?;
    Ok(())
}
