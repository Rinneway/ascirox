use std::alloc::Layout;

use crate::camera::{Camera, CameraProjection, View};
use crate::math::{ClipPosition, ClipSpace, LocalSpace, Projection, Transform, WorldSpace};
use crate::mesh::Mesh;

use super::clip::{ClipError, clip_segment, clip_triangle};
use super::line::rasterize_line;
use super::ndc::NdcPosition;
use super::triangle::rasterize_triangle;
use super::{Frame, Glyph, RenderError, Renderer};

#[cfg(test)]
mod tests;

/// How a mesh contributes fragments to a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderMode {
    /// Draw original triangle edges. Face interiors do not occlude other edges.
    Wireframe,
    /// Fill both sides of each visible triangle.
    Solid,
}

/// A single camera view with a shared depth buffer.
///
/// Start a pass with [Renderer::begin_frame]. Dropping it discards the frame.
#[must_use = "finish the pass to borrow the completed frame"]
pub struct RenderPass<'a> {
    renderer: &'a mut Renderer,
    view: View,
    projection: Projection,
    view_projection: Transform<WorldSpace, ClipSpace>,
    error: Option<RenderError>,
}

impl<'a> RenderPass<'a> {
    pub(super) fn new<P: CameraProjection>(renderer: &'a mut Renderer, camera: &Camera<P>) -> Self {
        Self {
            renderer,
            view: camera.view(),
            projection: camera.projection(),
            view_projection: camera.view_projection(),
            error: None,
        }
    }

    /// Projects a mesh in local space and draws it into the current frame.
    ///
    /// All draws share one depth buffer. The first fragment wins equal depths.
    /// Empty and fully clipped meshes contribute no fragments. Only referenced
    /// vertices must have finite projected coordinates.
    ///
    /// A failed draw invalidates this pass. Further draws and [Self::finish]
    /// return the same error. Start a new frame to recover.
    ///
    /// ```compile_fail
    /// use ascirox::math::{Transform, ViewSpace, WorldSpace};
    /// use ascirox::mesh::Mesh;
    /// use ascirox::renderer::{Glyph, RenderMode, RenderPass};
    /// fn wrong_space(pass: &mut RenderPass<'_>, mesh: &Mesh, view: &Transform<WorldSpace, ViewSpace>) {
    ///     let _ = pass.draw_mesh(mesh, view, RenderMode::Solid, Glyph::SPACE);
    /// }
    /// ```
    pub fn draw_mesh(
        &mut self,
        mesh: &Mesh,
        model: &Transform<LocalSpace, WorldSpace>,
        mode: RenderMode,
        glyph: Glyph,
    ) -> Result<(), RenderError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        if mesh.triangles().is_empty() {
            return Ok(());
        }
        draw(self, mesh, model, mode, glyph).inspect_err(|&error| self.error = Some(error))
    }

    /// Consumes the pass and borrows the completed cells without copying them.
    /// A failed pass returns its first error and never exposes a partial frame.
    ///
    /// ```compile_fail
    /// use ascirox::camera::{Camera, Perspective};
    /// use ascirox::renderer::{Glyph, Renderer};
    /// fn overwrite(renderer: &mut Renderer, camera: &Camera<Perspective>) {
    ///     let frame = renderer.begin_frame(camera, Glyph::SPACE).finish().unwrap();
    ///     let next = renderer.begin_frame(camera, Glyph::SPACE);
    ///     let _ = frame.get(0, 0);
    /// }
    /// ```
    pub fn finish(self) -> Result<Frame<'a>, RenderError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        Ok(self.renderer.framebuffer.frame())
    }
}

fn draw(
    pass: &mut RenderPass<'_>,
    mesh: &Mesh,
    model: &Transform<LocalSpace, WorldSpace>,
    mode: RenderMode,
    glyph: Glyph,
) -> Result<(), RenderError> {
    let mvp = pass.view_projection * *model;
    if !mvp.to_mat4().is_finite() {
        return Err(RenderError::NonFiniteTransform);
    }
    let model_view = pass.view * *model;

    let Renderer {
        framebuffer,
        projected,
    } = pass.renderer;
    let positions = mesh.positions();
    Layout::array::<ClipPosition>(positions.len()).map_err(|_| RenderError::SizeOverflow)?;
    projected.clear();
    projected
        .try_reserve(positions.len())
        .map_err(|_| RenderError::AllocationFailed)?;
    projected.extend(
        positions
            .iter()
            .map(|&point| pass.projection.project_after(model_view, mvp, point)),
    );

    let grid = framebuffer.viewport();
    for (triangle, face) in mesh.triangles().iter().enumerate() {
        // Mesh construction checks every index against the position buffer.
        let indices = face.indices().map(|index| index as usize);
        let screen = |position: ClipPosition| {
            NdcPosition::try_from(position)
                .map(|point| grid.to_screen(point))
                .map_err(|_| RenderError::InvalidProjection { triangle })
        };
        // The clipper reports an index local to the segment or triangle.
        let failure = |error, corners: &[usize]| match error {
            ClipError::NonFiniteInput { vertex } => RenderError::NonFiniteVertex {
                vertex: corners[vertex],
            },
            ClipError::PolygonOverflow => RenderError::ClippingFailed { triangle },
        };
        match mode {
            RenderMode::Wireframe => {
                let [a, b, c] = indices;
                for edge in [[a, b], [b, c], [c, a]] {
                    let segment = clip_segment(edge.map(|i| projected[i]))
                        .map_err(|error| failure(error, &edge))?;
                    if let Some([start, end]) = segment {
                        rasterize_line(framebuffer, [screen(start)?, screen(end)?], glyph);
                    }
                }
            }
            RenderMode::Solid => {
                let mut polygon = clip_triangle(indices.map(|i| projected[i]))
                    .map_err(|error| failure(error, &indices))?;
                polygon.align_fan();
                for [a, b, c] in polygon.triangles() {
                    rasterize_triangle(framebuffer, [screen(a)?, screen(b)?, screen(c)?], glyph);
                }
            }
        }
    }
    Ok(())
}
