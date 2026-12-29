//! Clip homogeneous positions before perspective division.

use crate::math::{ClipPosition, Vec4, wide};

#[cfg(test)]
mod tests;

type Vertex = [f64; 4];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ClipError {
    NonFiniteInput { vertex: usize },
    PolygonOverflow,
}

#[derive(Clone, Copy)]
enum ClipPlane {
    Near,
    Far,
    Left,
    Right,
    Bottom,
    Top,
}

// Clip depth first so that w >= z >= 0 before testing the sides.
const PLANES: [ClipPlane; 6] = [
    ClipPlane::Near,
    ClipPlane::Far,
    ClipPlane::Left,
    ClipPlane::Right,
    ClipPlane::Bottom,
    ClipPlane::Top,
];

impl ClipPlane {
    fn evaluate(self, [x, y, z, w]: Vertex) -> f64 {
        match self {
            Self::Near => z,
            Self::Far => w - z,
            Self::Left => w + x,
            Self::Right => w - x,
            Self::Bottom => w + y,
            Self::Top => w - y,
        }
    }

    fn intersection(self, a: Vertex, b: Vertex, da: f64, db: f64) -> Vertex {
        if da == 0.0 {
            return a;
        }
        if db == 0.0 {
            return b;
        }
        // Reversing a shared edge negates both numerator and denominator.
        let mut p: Vertex = std::array::from_fn(|i| {
            let numerator = if a[i].is_sign_positive() == b[i].is_sign_positive() {
                db * a[i] - da * b[i]
            } else {
                // Large opposite coordinates can cancel after w was rounded
                // away in d. Use linearity: d(b) * a_i - d(a) * b_i =
                // d(b * a_i - a * b_i), preserving the contribution of w.
                self.evaluate(std::array::from_fn(|j| b[j] * a[i] - a[j] * b[i]))
            };
            numerator / (db - da)
        });
        // Enforce the active plane exactly, even after cancellation.
        match self {
            Self::Near => p[2] = 0.0,
            Self::Far => p[2] = p[3],
            Self::Left => p[0] = -p[3],
            Self::Right => p[0] = p[3],
            Self::Bottom => p[1] = -p[3],
            Self::Top => p[1] = p[3],
        }
        p
    }
}

fn widen<const N: usize>(positions: [ClipPosition; N]) -> Result<[Vertex; N], ClipError> {
    let vertices = positions.map(|p| {
        let Vec4 { x, y, z, w } = p.to_vec4();
        [x, y, z, w].map(f64::from)
    });
    if let Some(vertex) = vertices
        .iter()
        .position(|v| v.iter().any(|c| !c.is_finite()))
    {
        return Err(ClipError::NonFiniteInput { vertex });
    }
    Ok(vertices)
}

fn projectable(vertex: Vertex) -> Option<ClipPosition> {
    let [x, y, z, w] = vertex.map(|c| c as f32);
    // The origin satisfies all six inequalities but has no perspective image.
    (w > 0.0).then_some(ClipPosition::new(Vec4::new(x, y, z, w)))
}

/// Clips an original wireframe edge in endpoint order. A point contact
/// yields two equal endpoints. A segment with no projectable point is empty.
pub(super) fn clip_segment(
    positions: [ClipPosition; 2],
) -> Result<Option<[ClipPosition; 2]>, ClipError> {
    let [mut a, mut b] = widen(positions)?;
    for plane in PLANES {
        let da = plane.evaluate(a);
        let db = plane.evaluate(b);
        match (da >= 0.0, db >= 0.0) {
            (true, true) => continue,
            (false, false) => return Ok(None),
            (false, true) => a = plane.intersection(a, b, da, db),
            (true, false) => b = plane.intersection(a, b, da, db),
        }
    }
    Ok(match (projectable(a), projectable(b)) {
        (Some(a), Some(b)) => Some([a, b]),
        (Some(p), None) | (None, Some(p)) => Some([p, p]),
        (None, None) => None,
    })
}

// Each half-space can add at most one corner to a convex polygon.
const CAPACITY: usize = 3 + PLANES.len();

/// Visible corners in input winding order, with no closing duplicate.
#[derive(Debug)]
pub(super) struct ClippedPolygon {
    vertices: [ClipPosition; CAPACITY],
    len: usize,
}

impl ClippedPolygon {
    const EMPTY: Self = Self {
        vertices: [ClipPosition::new(Vec4::new(0.0, 0.0, 0.0, 0.0)); CAPACITY],
        len: 0,
    };

    pub(super) fn vertices(&self) -> &[ClipPosition] {
        &self.vertices[..self.len]
    }

    /// Pick the same fan root for every rotation or reversal of the input.
    /// Different diagonals can change interpolated depths after rounding.
    pub(super) fn align_fan(&mut self) {
        let vertices = &mut self.vertices[..self.len];
        let root = (0..vertices.len()).min_by_key(|&i| {
            let Vec4 { x, y, z, w } = vertices[i].to_vec4();
            // Only a stable ordering is needed. Treat both signs of zero alike.
            [x, y, z, w].map(|v| if v == 0.0 { 0 } else { v.to_bits() })
        });
        if let Some(root) = root {
            vertices.rotate_left(root);
        }
    }

    /// Yields a triangle fan for filling. Wireframes use the original
    /// clipped edges, so they never draw the fan's internal diagonals.
    pub(super) fn triangles(&self) -> impl Iterator<Item = [ClipPosition; 3]> + '_ {
        let vertices = self.vertices();
        (2..vertices.len()).map(move |i| [vertices[0], vertices[i - 1], vertices[i]])
    }

    fn from_clipped(input: &[Vertex]) -> Self {
        let mut polygon = Self::EMPTY;
        // Distinct intersections can round to the same stored position.
        for point in input.iter().copied().filter_map(projectable) {
            if polygon.vertices().last() != Some(&point) {
                polygon.vertices[polygon.len] = point;
                polygon.len += 1;
            }
        }
        if polygon.len > 1 && polygon.vertices().first() == polygon.vertices().last() {
            polygon.len -= 1;
        }
        if polygon.len < 3 {
            polygon.len = 0;
        }
        polygon
    }
}

// The determinant of the (x, y, w) rows is zero for an edge-on face.
// Check the original vertices before clipping or division can move them.
fn zero_projected_area(vertices: [Vertex; 3]) -> bool {
    let [[ax, ay, _, aw], [bx, by, _, bw], [cx, cy, _, cw]] = vertices;
    let terms = [
        (ax * by, cw),
        (-ay * bx, cw),
        (bx * cy, aw),
        (-by * cx, aw),
        (cx * ay, bw),
        (-cy * ax, bw),
    ];
    let products = terms.map(|(xy, w)| xy * w);
    // A product of two f32 inputs is exact in f64. Bound the rounding from
    // the third factor and the five additions to skip the common case.
    let magnitude = products.iter().map(|p| p.abs()).sum::<f64>();
    if products.iter().sum::<f64>().abs() > 8.0 * f64::EPSILON * magnitude {
        return false;
    }

    // Resolve cancellation exactly so even very thin visible faces survive.
    let mut parts = [0.0; 12];
    for (i, (xy, w)) in terms.into_iter().enumerate() {
        parts[2 * i] = products[i];
        parts[2 * i + 1] = xy.mul_add(w, -products[i]);
    }
    wide::sums_to_zero(parts)
}

/// Clips a filled triangle using Sutherland-Hodgman. Keep both work buffers
/// in double precision and exchange their borrows after each plane.
pub(super) fn clip_triangle(positions: [ClipPosition; 3]) -> Result<ClippedPolygon, ClipError> {
    let vertices = widen(positions)?;
    if zero_projected_area(vertices) {
        return Ok(ClippedPolygon::EMPTY);
    }
    let mut first = [[0.0; 4]; CAPACITY];
    let mut second = [[0.0; 4]; CAPACITY];
    first[..3].copy_from_slice(&vertices);
    let (mut input, mut output) = (&mut first, &mut second);
    let mut len = 3;
    for plane in PLANES {
        len = clip_against(plane, &input[..len], output)?;
        if len < 3 {
            return Ok(ClippedPolygon::EMPTY);
        }
        std::mem::swap(&mut input, &mut output);
    }
    Ok(ClippedPolygon::from_clipped(&input[..len]))
}

fn clip_against(
    plane: ClipPlane,
    input: &[Vertex],
    output: &mut [Vertex; CAPACITY],
) -> Result<usize, ClipError> {
    let mut slots = output.iter_mut();
    let mut a = input[input.len() - 1];
    let mut da = plane.evaluate(a);
    for &b in input {
        let db = plane.evaluate(b);
        // Only strict crossings create a vertex. Endpoints on the plane
        // already enter the output once as the end of their incoming edge.
        if (da < 0.0 && db > 0.0) || (da > 0.0 && db < 0.0) {
            *slots.next().ok_or(ClipError::PolygonOverflow)? = plane.intersection(a, b, da, db);
        }
        if db >= 0.0 {
            *slots.next().ok_or(ClipError::PolygonOverflow)? = b;
        }
        a = b;
        da = db;
    }
    Ok(CAPACITY - slots.len())
}
