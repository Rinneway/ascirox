use super::{Viewport, framebuffer::Framebuffer, ndc::NdcPosition, screen::ScreenPosition};
use crate::math::{ClipPosition, Vec4};

/// Build a sample through the same coordinate conversions as a projected vertex.
pub(super) fn point(grid: Viewport, x: f32, y: f32, depth: f32) -> ScreenPosition {
    let clip = ClipPosition::new(Vec4::new(
        2.0 * x / grid.width() as f32 - 1.0,
        1.0 - 2.0 * y / grid.height() as f32,
        depth,
        1.0,
    ));
    screen(grid, clip)
}

pub(super) fn screen(grid: Viewport, clip: ClipPosition) -> ScreenPosition {
    grid.to_screen(NdcPosition::try_from(clip).unwrap())
}

pub(super) fn rows(buffer: &Framebuffer) -> Vec<String> {
    buffer
        .frame()
        .rows()
        .map(|row| row.iter().map(|g| g.as_char()).collect())
        .collect()
}
