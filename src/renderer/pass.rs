use crate::math::{ClipSpace, Transform, WorldSpace};

use super::{Frame, RenderError, Renderer};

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
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "Mesh drawing will use the captured matrix")
    )]
    view_projection: Transform<WorldSpace, ClipSpace>,
    error: Option<RenderError>,
}

impl<'a> RenderPass<'a> {
    pub(super) fn new(
        renderer: &'a mut Renderer,
        view_projection: Transform<WorldSpace, ClipSpace>,
    ) -> Self {
        Self {
            renderer,
            view_projection,
            error: None,
        }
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
