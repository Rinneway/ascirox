//! Depth-tested DDA rasterization of clipped wireframe edges.

use super::{Glyph, framebuffer::Framebuffer, screen::ScreenPosition};

#[cfg(test)]
mod tests;

/// Draws both endpoints of an edge mapped to the target viewport.
pub(super) fn rasterize_line(
    buffer: &mut Framebuffer,
    endpoints: [ScreenPosition; 2],
    glyph: Glyph,
) {
    let grid = buffer.viewport();
    let mut plot = |x: f64, y: f64, depth: f64| {
        // The right and bottom clip boundaries belong to the last cells.
        let column = (x.floor() as usize).min(grid.width() - 1);
        let row = (y.floor() as usize).min(grid.height() - 1);
        buffer.write_fragment(column, row, depth as f32, glyph);
    };

    let [[x0, y0, z0], [x1, y1, z1]] =
        endpoints.map(|p| [p.x(grid), p.y(grid), f64::from(p.depth())]);
    let steps = (x1 - x0).abs().max((y1 - y0).abs()).ceil() as usize;
    if steps == 0 {
        plot(x0, y0, z0.min(z1));
        return;
    }

    for i in 0..=steps {
        // Divide last so integer crossings stay on the boundary. Reversing
        // the line exchanges the two terms at the corresponding sample.
        let lerp = |a: f64, b: f64| ((steps - i) as f64 * a + i as f64 * b) / steps as f64;
        plot(lerp(x0, x1), lerp(y0, y1), lerp(z0, z1));
    }
}
