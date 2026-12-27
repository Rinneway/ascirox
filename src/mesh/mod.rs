//! Indexed triangles in model-local space.

mod error;
mod triangle;

use crate::math::{Point3, wide};

pub use error::MeshError;
pub use triangle::Triangle;

/// An indexed mesh with separate buffers for local positions and triangles.
///
/// The mesh owns both buffers. Callers can share a mesh across model transforms
/// and borrow its contents without copying them.
///
/// ```compile_fail
/// use ascirox::math::{Point, WorldSpace};
/// use ascirox::mesh::Mesh;
/// let world = Point::<WorldSpace>::new(1.0, 0.0, 0.0);
/// let _ = Mesh::new(vec![world], vec![]);
/// ```
///
/// ```compile_fail
/// use ascirox::mesh::Mesh;
/// fn edit(mesh: &mut Mesh) {
///     mesh.triangles().reverse();
/// }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    positions: Vec<Point3>,
    triangles: Vec<Triangle>,
}

impl Mesh {
    /// Takes ownership of both buffers and preserves their order and winding.
    /// Empty meshes and unused positions are allowed.
    ///
    /// Rejects non-finite positions, out-of-bounds indices and zero-area
    /// triangles. Positions are checked first, then triangles in input order.
    ///
    /// ```compile_fail
    /// use ascirox::mesh::Mesh;
    /// let positions = Vec::new();
    /// let mesh = Mesh::new(positions, Vec::new()).unwrap();
    /// let count = positions.len();
    /// ```
    pub fn new(positions: Vec<Point3>, triangles: Vec<Triangle>) -> Result<Self, MeshError> {
        if let Some(position) = positions.iter().position(|p| !p.to_vec3().is_finite()) {
            return Err(MeshError::NonFinitePosition { position });
        }

        for (triangle, face) in triangles.iter().enumerate() {
            let points =
                resolve(&positions, *face).map_err(|index| MeshError::IndexOutOfBounds {
                    triangle,
                    index,
                    position_count: positions.len(),
                })?;
            if wide::are_collinear(points.map(Point3::to_vec3)) {
                return Err(MeshError::DegenerateTriangle { triangle });
            }
        }
        Ok(Self {
            positions,
            triangles,
        })
    }

    /// Borrows all local positions in index order.
    pub fn positions(&self) -> &[Point3] {
        &self.positions
    }

    /// Borrows all indexed faces in input order.
    pub fn triangles(&self) -> &[Triangle] {
        &self.triangles
    }

    /// Returns the corners in winding order, or `None` if the triangle is absent.
    pub fn triangle_positions(&self, triangle: usize) -> Option<[Point3; 3]> {
        let face = *self.triangles.get(triangle)?;
        resolve(&self.positions, face).ok()
    }
}

// Return the first invalid index without truncating it to the platform's usize.
fn resolve(positions: &[Point3], face: Triangle) -> Result<[Point3; 3], u32> {
    let [a, b, c] = face.indices().map(|index| {
        usize::try_from(index)
            .ok()
            .and_then(|i| positions.get(i))
            .copied()
            .ok_or(index)
    });
    Ok([a?, b?, c?])
}
