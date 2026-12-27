use super::MeshError;

/// Three distinct, zero-based position indices in winding order.
///
/// The front face is the side from which the corners appear counterclockwise.
/// Reversing the winding swaps the front and back faces.
///
/// ```compile_fail
/// use ascirox::mesh::Triangle;
/// let mut face = Triangle::new([0, 1, 2]).unwrap();
/// face.indices[1] = 0;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Triangle {
    indices: [u32; 3],
}

impl Triangle {
    /// Preserves the supplied order and rejects repeated indices.
    /// Bounds and area are checked when assembling the mesh.
    pub const fn new(indices: [u32; 3]) -> Result<Self, MeshError> {
        let [a, b, c] = indices;
        if a == b || a == c {
            return Err(MeshError::RepeatedIndex { index: a });
        }
        if b == c {
            return Err(MeshError::RepeatedIndex { index: b });
        }
        Ok(Self { indices })
    }

    /// Returns the three position indices in winding order.
    pub const fn indices(self) -> [u32; 3] {
        self.indices
    }

    /// Reverses the winding while keeping the first corner fixed.
    #[must_use]
    pub const fn reversed(self) -> Self {
        let [a, b, c] = self.indices;
        Self { indices: [a, c, b] }
    }

    /// Reports whether a corner refers to the given position index.
    pub fn contains_index(self, index: u32) -> bool {
        self.indices.contains(&index)
    }
}
