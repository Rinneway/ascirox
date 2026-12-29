//! CPU rendering into a reusable grid of ASCII cells.

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "The draw pipeline will call the clippers")
)]
mod clip;
mod error;
mod framebuffer;
mod glyph;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "The wireframe pass will rasterize clipped edges")
)]
mod line;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "The draw pipeline will normalize clipped vertices"
    )
)]
mod ndc;
mod pass;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "The draw pipeline will map vertices to the screen"
    )
)]
mod screen;
#[cfg(test)]
mod test_support;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "The solid pass will rasterize clipped triangles")
)]
mod triangle;
mod viewport;

use crate::camera::{Camera, CameraProjection};
use framebuffer::Framebuffer;

pub use error::{GlyphError, RenderError, ViewportError};
pub use framebuffer::Frame;
pub use glyph::Glyph;
pub use pass::{RenderMode, RenderPass};
pub use viewport::Viewport;

/// Owns the ASCII cells and depth buffer shared by successive frames.
pub struct Renderer {
    framebuffer: Framebuffer,
}

impl Renderer {
    /// Allocates a blank frame. Returns an error if its buffers cannot be allocated.
    pub fn new(viewport: Viewport) -> Result<Self, RenderError> {
        Ok(Self {
            framebuffer: Framebuffer::new(viewport)?,
        })
    }

    /// Returns the active grid and its cell proportions.
    pub const fn viewport(&self) -> Viewport {
        self.framebuffer.viewport()
    }

    /// Replaces the frame buffers only after the new allocation succeeds.
    /// Update the camera projection if the viewport aspect ratio changes.
    pub fn resize(&mut self, viewport: Viewport) -> Result<(), RenderError> {
        if self.viewport() != viewport {
            self.framebuffer = Framebuffer::new(viewport)?;
        }
        Ok(())
    }

    /// Clears the cells and depth buffer and captures the camera's view-projection matrix.
    /// The pass borrows the renderer exclusively. The camera can be reused immediately.
    ///
    /// ```compile_fail
    /// use ascirox::camera::{Camera, Perspective};
    /// use ascirox::renderer::{Glyph, Renderer};
    /// fn overlap(renderer: &mut Renderer, camera: &Camera<Perspective>) {
    ///     let pass = renderer.begin_frame(camera, Glyph::SPACE);
    ///     let other = renderer.begin_frame(camera, Glyph::SPACE);
    ///     let _ = pass.finish();
    /// }
    /// ```
    pub fn begin_frame<P: CameraProjection>(
        &mut self,
        camera: &Camera<P>,
        background: Glyph,
    ) -> RenderPass<'_> {
        self.framebuffer.clear(background);
        RenderPass::new(self, camera.view_projection())
    }
}
