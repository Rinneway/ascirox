//! Triangle coverage at cell centers with screen-space depth interpolation.

use std::ops::Range;

use super::{Glyph, framebuffer::Framebuffer, screen::ScreenPosition};

#[cfg(test)]
mod tests;

/// Reversing a shared edge negates all three coefficients.
#[derive(Debug, Clone, Copy)]
struct Edge {
    a: f64,
    b: f64,
    c: f64,
    top_left: bool,
}

impl Edge {
    fn new(start: ScreenPosition, end: ScreenPosition) -> Self {
        let [x0, y0, x1, y1] = [start.x(), start.y(), end.x(), end.y()].map(f64::from);
        let dx = x1 - x0;
        let dy = y1 - y0;
        Self {
            a: -dy,
            b: dx,
            c: x0 * y1 - y0 * x1,
            // Screen Y increases downward. The interior has positive edge values.
            top_left: dy < 0.0 || (dy == 0.0 && dx > 0.0),
        }
    }

    fn evaluate(self, x: f64, y: f64) -> f64 {
        self.a * x + self.b * y + self.c
    }

    fn accepts(self, value: f64) -> bool {
        value > 0.0 || (value == 0.0 && self.top_left)
    }
}

/// All indices whose centers lie in the closed interval spanned by the vertices.
fn sample_range(coords: [f32; 3], limit: usize) -> Range<usize> {
    let [a, b, c] = coords.map(f64::from);
    let start = (a.min(b).min(c) - 0.5).ceil() as usize;
    let end = (a.max(b).max(c) + 0.5).floor() as usize;
    start.min(limit)..end.min(limit)
}

/// Fills either winding of a clipped triangle in the target viewport.
pub(super) fn rasterize_triangle(
    buffer: &mut Framebuffer,
    mut vertices: [ScreenPosition; 3],
    glyph: Glyph,
) {
    let [a, b, c] = vertices;
    let area = Edge::new(a, b).evaluate(f64::from(c.x()), f64::from(c.y()));
    if area == 0.0 {
        return;
    }
    if area < 0.0 {
        vertices.swap(1, 2);
    }
    let area = area.abs();

    let grid = buffer.frame().viewport();
    let columns = sample_range(vertices.map(ScreenPosition::x), grid.width());
    let rows = sample_range(vertices.map(ScreenPosition::y), grid.height());
    if columns.is_empty() || rows.is_empty() {
        return;
    }

    // Each edge supplies the weight of the opposite vertex.
    let [a, b, c] = vertices;
    let bc = Edge::new(b, c);
    let ca = Edge::new(c, a);
    let ab = Edge::new(a, b);
    let [za, zb, zc] = vertices.map(|p| f64::from(p.depth()));
    for row in rows {
        let y = row as f64 + 0.5;
        for column in columns.clone() {
            let x = column as f64 + 0.5;
            let wa = bc.evaluate(x, y);
            let wb = ca.evaluate(x, y);
            let wc = ab.evaluate(x, y);
            if bc.accepts(wa) && ca.accepts(wb) && ab.accepts(wc) {
                let depth = (wa * za + wb * zb + wc * zc) / area;
                buffer.write_fragment(column, row, depth as f32, glyph);
            }
        }
    }
}
