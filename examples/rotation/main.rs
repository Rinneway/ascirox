//! Rotate three shaded models in an ANSI terminal or print one still per model.

mod geometry;
#[cfg(test)]
mod tests;

use std::error::Error;
use std::f32::consts::{FRAC_PI_4, TAU};
use std::io::{self, IsTerminal, Write};
use std::thread;
use std::time::{Duration, Instant};

use ascirox::camera::{Camera, Perspective};
use ascirox::math::{
    Direction, Direction3, LocalSpace, Point, Transform, UnitQuat, Vec3, WorldSpace,
};
use ascirox::mesh::MeshError;
use ascirox::renderer::{Glyph, RenderMode, Renderer, Viewport};
use geometry::Face;

const WIDTH: usize = 76;
const HEIGHT: usize = 22;
const SECONDS_PER_MODEL: u64 = 6;
const SHADES: &[u8] = b":-=+*ox%#@";

struct Model {
    name: &'static str,
    faces: Vec<Face>,
    rotation: fn(f32) -> UnitQuat,
}

fn models() -> Result<[Model; 3], MeshError> {
    Ok([
        Model {
            name: "01 / 03    CUBE",
            faces: geometry::cube()?,
            // Spin first, then tilt the whole cube so the top stays visible.
            rotation: |t| {
                UnitQuat::rotation_x(0.52 + 0.14 * t.sin()).unwrap()
                    * UnitQuat::rotation_y(0.65 + t).unwrap()
            },
        },
        Model {
            name: "02 / 03    TORUS",
            faces: geometry::torus()?,
            rotation: |t| UnitQuat::from_euler(0.65 + t, 0.18, 0.5 * t - 0.5).unwrap(),
        },
        Model {
            name: "03 / 03    TREFOIL KNOT",
            faces: geometry::trefoil()?,
            rotation: |t| UnitQuat::from_euler(0.15 + 0.48 * t.sin(), 0.44 * t.sin(), t).unwrap(),
        },
    ])
}

struct Demo {
    models: [Model; 3],
    camera: Camera<Perspective>,
    renderer: Renderer,
}

impl Demo {
    fn new() -> Result<Self, Box<dyn Error>> {
        let grid = Viewport::new(WIDTH, HEIGHT)?;
        let lens = Perspective::new(FRAC_PI_4, grid.aspect_ratio(), 0.1, 50.0)?;
        Ok(Self {
            models: models()?,
            camera: Camera::from_pose(Point::new(0.0, 0.0, 0.0), UnitQuat::IDENTITY, lens)?,
            renderer: Renderer::new(grid)?,
        })
    }

    fn draw(&mut self, elapsed: Duration, output: &mut Vec<u8>) -> Result<(), Box<dyn Error>> {
        let index = (elapsed.as_secs() / SECONDS_PER_MODEL) % self.models.len() as u64;
        let model = &self.models[index as usize];
        let phase = (elapsed.as_secs_f64() / SECONDS_PER_MODEL as f64).fract() as f32 * TAU;
        let rotation = (model.rotation)(phase);
        let transform = Transform::<LocalSpace, WorldSpace>::from_trs(
            Direction::new(0.0, 0.0, -4.6),
            rotation,
            Vec3::ONE,
        )
        .unwrap();

        // Rotate the unit light direction into local space once for all the faces.
        let light = rotation
            .inverse()
            .rotate_direction(Direction3::new(-0.48, 0.6, 0.64))
            .to_vec3();
        let mut pass = self.renderer.begin_frame(&self.camera, Glyph::SPACE);
        for face in &model.faces {
            let brightness = face.normal.to_vec3().dot(light).clamp(0.0, 1.0);
            let shade = (brightness * (SHADES.len() - 1) as f32).round() as usize;
            pass.draw_mesh(
                &face.mesh,
                &transform,
                RenderMode::Solid,
                Glyph::new(SHADES[shade])?,
            )?;
        }

        for row in pass.finish()?.rows() {
            output.extend(row.iter().map(|g| g.as_byte()));
            output.push(b'\n');
        }
        writeln!(output, "{:^WIDTH$}", model.name)?;
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut demo = Demo::new()?;
    let mut bytes = Vec::with_capacity((WIDTH + 1) * (HEIGHT + 1) + 8);
    let mut stdout = io::stdout().lock();
    if !stdout.is_terminal() {
        for i in 0..demo.models.len() {
            demo.draw(
                Duration::from_secs(i as u64 * SECONDS_PER_MODEL),
                &mut bytes,
            )?;
        }
        stdout.write_all(&bytes)?;
        return Ok(());
    }

    let interval = Duration::from_secs_f64(1.0 / 30.0);
    let start = Instant::now();
    loop {
        let tick = Instant::now();
        demo.draw(tick.duration_since(start), &mut bytes)?;
        stdout.write_all(&bytes)?;
        stdout.flush()?;
        bytes.clear();
        // Move up over the previous frame and its caption, leaving scrollback intact.
        write!(bytes, "\x1b[{}A\r", HEIGHT + 1)?;
        thread::sleep(interval.saturating_sub(tick.elapsed()));
    }
}
