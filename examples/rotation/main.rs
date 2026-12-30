//! Rotate shaded models in an ANSI terminal or print one still per model.

mod geometry;
mod tesseract;
#[cfg(test)]
mod tests;

use std::borrow::Cow;
use std::error::Error;
use std::f32::consts::{FRAC_PI_4, TAU};
use std::io::{self, IsTerminal, Write};
use std::thread;
use std::time::{Duration, Instant};

use ascirox::camera::{Camera, Perspective};
use ascirox::lighting::DirectionalLight;
use ascirox::math::{Direction, LocalSpace, Point, Transform, UnitQuat, Vec3, WorldSpace};
use ascirox::mesh::{Mesh, MeshError};
use ascirox::renderer::{Glyph, GlyphRamp, Renderer, Viewport};

const WIDTH: usize = 100;
const HEIGHT: usize = 40;
const SECONDS_PER_MODEL: u64 = 6;
const FPS: u64 = 30;

enum Geometry {
    Fixed(Mesh),
    Tesseract,
}

struct Model {
    name: &'static str,
    geometry: Geometry,
    rotation: fn(f32) -> UnitQuat,
}

impl Model {
    fn mesh(&self, phase: f32) -> Result<Cow<'_, Mesh>, MeshError> {
        match &self.geometry {
            Geometry::Fixed(mesh) => Ok(Cow::Borrowed(mesh)),
            // A half turn flips both X and W signs, restoring the same shape.
            Geometry::Tesseract => Ok(Cow::Owned(tesseract::mesh(phase * 0.5)?)),
        }
    }
}

fn models() -> Result<[Model; 4], MeshError> {
    Ok([
        Model {
            name: "01 / 04    CUBE",
            geometry: Geometry::Fixed(geometry::cube()?),
            // Spin first, then tilt the whole cube so the top stays visible.
            rotation: |t| {
                UnitQuat::rotation_x(0.52 + 0.14 * t.sin()).unwrap()
                    * UnitQuat::rotation_y(0.65 + t).unwrap()
            },
        },
        Model {
            name: "02 / 04    TORUS",
            geometry: Geometry::Fixed(geometry::torus()?),
            rotation: |t| UnitQuat::from_euler(0.65 + t, 0.18, 0.5 * t - 0.5).unwrap(),
        },
        Model {
            name: "03 / 04    TREFOIL KNOT",
            geometry: Geometry::Fixed(geometry::trefoil()?),
            rotation: |t| UnitQuat::from_euler(0.15 + 0.48 * t.sin(), 0.44 * t.sin(), t).unwrap(),
        },
        Model {
            name: "04 / 04    TESSERACT (4D -> 3D)",
            geometry: Geometry::Tesseract,
            rotation: |t| {
                UnitQuat::from_euler(0.11 + 0.035 * t.sin(), -0.075 + 0.56 * t.sin(), 0.0).unwrap()
            },
        },
    ])
}

struct Demo {
    models: [Model; 4],
    camera: Camera<Perspective>,
    renderer: Renderer,
    light: DirectionalLight,
    ramp: GlyphRamp,
}

impl Demo {
    fn new() -> Result<Self, Box<dyn Error>> {
        let grid = Viewport::new(WIDTH, HEIGHT)?;
        let lens = Perspective::new(FRAC_PI_4, grid.aspect_ratio(), 0.1, 50.0)?;
        Ok(Self {
            models: models()?,
            camera: Camera::from_pose(Point::new(0.0, 0.0, 0.0), UnitQuat::IDENTITY, lens)?,
            renderer: Renderer::new(grid)?,
            light: DirectionalLight::new(Direction::new(-0.48, 0.6, 0.64), 0.0)?,
            ramp: GlyphRamp::default(),
        })
    }

    fn draw(&mut self, elapsed: Duration, output: &mut Vec<u8>) -> Result<(), Box<dyn Error>> {
        let index = (elapsed.as_secs() / SECONDS_PER_MODEL) % self.models.len() as u64;
        let model = &self.models[index as usize];
        let phase = (elapsed.as_secs_f64() / SECONDS_PER_MODEL as f64).fract() as f32 * TAU;
        let mesh = model.mesh(phase)?;
        let rotation = (model.rotation)(phase);
        let transform = Transform::<LocalSpace, WorldSpace>::from_trs(
            Direction::new(0.0, 0.0, -4.6),
            rotation,
            Vec3::ONE,
        )
        .unwrap();

        let mut pass = self.renderer.begin_frame(&self.camera, Glyph::SPACE);
        pass.draw_lit_mesh(&mesh, &transform, &self.light, &self.ramp)?;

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

    let interval = Duration::from_secs_f64(1.0 / FPS as f64);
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
