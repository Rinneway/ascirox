use std::f32::consts::FRAC_PI_2;
use std::fmt::Display;

use ascirox::camera::{Camera, Perspective};
use ascirox::lighting::DirectionalLight;
use ascirox::math::{Direction, Point, Point3, Transform, UnitQuat, Vec3};
use ascirox::mesh::{Mesh, Triangle};
use ascirox::output;
use ascirox::renderer::{Glyph, GlyphRamp, RenderError, RenderMode, Renderer, Viewport};
use pyo3::exceptions::{PyMemoryError, PyOverflowError, PyValueError};
use pyo3::prelude::*;

fn invalid(error: impl Display) -> PyErr {
    PyValueError::new_err(error.to_string())
}

fn render_error(error: RenderError) -> PyErr {
    match error {
        RenderError::AllocationFailed => PyMemoryError::new_err(error.to_string()),
        RenderError::SizeOverflow => PyOverflowError::new_err(error.to_string()),
        _ => invalid(error),
    }
}

/// An immutable set of XYZ vertices and zero-based triangle indices.
#[pyclass(name = "Mesh", module = "ascirox", frozen)]
struct PyMesh(Mesh);

#[pymethods]
impl PyMesh {
    #[new]
    fn new(vertices: Vec<[f32; 3]>, triangles: Vec<[u32; 3]>) -> PyResult<Self> {
        let points = vertices
            .into_iter()
            .map(|[x, y, z]| Point3::new(x, y, z))
            .collect();
        let faces = triangles
            .into_iter()
            .map(Triangle::new)
            .collect::<Result<_, _>>()
            .map_err(invalid)?;
        Mesh::new(points, faces).map(Self).map_err(invalid)
    }
}

/// A direction toward the light source and an ASCII ramp from dark to bright.
#[pyclass(name = "DirectionalLight", module = "ascirox", frozen)]
struct PyLight {
    light: DirectionalLight,
    ramp: GlyphRamp,
}

#[pymethods]
impl PyLight {
    #[new]
    #[pyo3(signature = (direction, *, ambient=0.2, ramp=None))]
    fn new(direction: [f32; 3], ambient: f32, ramp: Option<&str>) -> PyResult<Self> {
        let [x, y, z] = direction;
        Ok(Self {
            light: DirectionalLight::new(Direction::new(x, y, z), ambient).map_err(invalid)?,
            ramp: ramp
                .map(GlyphRamp::new)
                .transpose()
                .map_err(invalid)?
                .unwrap_or_default(),
        })
    }
}

/// A reusable ASCII grid with a perspective camera looking down the negative Z axis.
#[pyclass(name = "Renderer", module = "ascirox")]
struct PyRenderer {
    renderer: Renderer,
    camera: Camera<Perspective>,
}

fn lens_for(grid: Viewport) -> PyResult<Perspective> {
    Perspective::new(FRAC_PI_2, grid.aspect_ratio(), 0.1, 100.).map_err(invalid)
}

#[pymethods]
impl PyRenderer {
    #[new]
    #[pyo3(signature = (width, height, *, cell_aspect=0.5))]
    fn new(width: usize, height: usize, cell_aspect: f32) -> PyResult<Self> {
        let grid = Viewport::with_cell_aspect(width, height, cell_aspect).map_err(invalid)?;
        let camera = Camera::from_pose(Point::new(0., 0., 0.), UnitQuat::IDENTITY, lens_for(grid)?)
            .map_err(invalid)?;
        let renderer = Renderer::new(grid).map_err(render_error)?;
        Ok(Self { renderer, camera })
    }

    /// Change the grid dimensions while keeping the cell proportions.
    fn resize(&mut self, width: usize, height: usize) -> PyResult<()> {
        let current = self.renderer.viewport();
        let grid =
            Viewport::with_cell_aspect(width, height, current.cell_aspect()).map_err(invalid)?;
        if grid != current {
            // Validate the lens before replacing either half of the working pair.
            let camera = self.camera.with_lens(lens_for(grid)?).map_err(invalid)?;
            self.renderer.resize(grid).map_err(render_error)?;
            self.camera = camera;
        }
        Ok(())
    }

    /// Draw one mesh and return a newline-terminated string. XYZ angles are in radians.
    #[pyo3(signature = (
        mesh, *, position=(0., 0., -3.), rotation=(0., 0., 0.),
        glyph=None, wireframe=false, light=None
    ))]
    fn render(
        &mut self,
        mesh: &PyMesh,
        position: (f32, f32, f32),
        rotation: (f32, f32, f32),
        glyph: Option<char>,
        wireframe: bool,
        light: Option<&PyLight>,
    ) -> PyResult<String> {
        let orientation = UnitQuat::from_euler(rotation.0, rotation.1, rotation.2)
            .ok_or_else(|| invalid("rotation must be finite"))?;
        let offset = Direction::new(position.0, position.1, position.2);
        let model = Transform::from_trs(offset, orientation, Vec3::ONE)
            .ok_or_else(|| invalid("position must be finite"))?;

        let mut pass = self.renderer.begin_frame(&self.camera, Glyph::SPACE);
        if let Some(light) = light {
            if wireframe || glyph.is_some() {
                return Err(invalid("light cannot be combined with wireframe or glyph"));
            }
            pass.draw_lit_mesh(&mesh.0, &model, &light.light, &light.ramp)
        } else {
            let glyph = Glyph::try_from(glyph.unwrap_or('#')).map_err(invalid)?;
            let mode = if wireframe {
                RenderMode::Wireframe
            } else {
                RenderMode::Solid
            };
            pass.draw_mesh(&mesh.0, &model, mode, glyph)
        }
        .map_err(render_error)?;
        let frame = pass.finish().map_err(render_error)?;
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(frame.glyphs().len() + frame.height())
            .map_err(|_| render_error(RenderError::AllocationFailed))?;
        output::write_frame(&mut bytes, frame)?;
        String::from_utf8(bytes).map_err(invalid)
    }
}

/// Return (columns, rows) for the terminal on standard output, or raise OSError.
#[pyfunction]
fn terminal_size() -> PyResult<(usize, usize)> {
    Ok(output::terminal_size()?)
}

/// Leave the last column unused and reserve rows for captions. Return None if full.
#[pyfunction]
#[pyo3(signature = (size, reserved_rows=0))]
fn available_frame_size(size: (usize, usize), reserved_rows: usize) -> Option<(usize, usize)> {
    output::available_frame_size(size, reserved_rows)
}

#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<PyMesh>()?;
    module.add_class::<PyLight>()?;
    module.add_class::<PyRenderer>()?;
    module.add_function(wrap_pyfunction!(terminal_size, module)?)?;
    module.add_function(wrap_pyfunction!(available_frame_size, module)?)?;
    Ok(())
}
