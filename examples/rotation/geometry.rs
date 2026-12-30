use std::f32::consts::TAU;

use ascirox::math::{Direction3, LocalSpace, Normal, Point3, Transform, Vec3, WorldSpace};
use ascirox::mesh::{Mesh, MeshError, Triangle};

// Each draw takes one glyph, so the two triangles of a face share a mesh.
pub struct Face {
    pub mesh: Mesh,
    diagonals: [Direction3; 2],
}

impl Face {
    fn new(corners: [Vec3; 4]) -> Result<Self, MeshError> {
        let points = corners.map(|v| Point3::new(v.x, v.y, v.z));
        let [a, b, c, d] = points;
        let mesh = Mesh::new(
            points.to_vec(),
            vec![Triangle::new([0, 1, 2])?, Triangle::new([0, 2, 3])?],
        )?;
        Ok(Self {
            mesh,
            diagonals: [c - a, d - b],
        })
    }

    pub fn world_normal(
        &self,
        model: &Transform<LocalSpace, WorldSpace>,
    ) -> Option<Normal<WorldSpace>> {
        // The diagonal cross product combines both triangle normals by area.
        // Transform directions so translation cannot affect the result.
        let [a, b] = self.diagonals;
        Normal::try_from_edges(*model * a, *model * b)
    }
}

pub fn cube() -> Result<Vec<Face>, MeshError> {
    let mut faces = Vec::with_capacity(6);
    for (axis, right) in [(Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Z), (Vec3::Z, Vec3::X)] {
        for center in [axis, -axis] {
            let up = center.cross(right);
            let corners = [
                center - right - up,
                center + right - up,
                center + right + up,
                center - right + up,
            ];
            faces.push(Face::new(corners.map(|v| v * 0.94))?);
        }
    }
    Ok(faces)
}

pub fn torus() -> Result<Vec<Face>, MeshError> {
    tube::<16>(48, 0.46, |t| {
        let (s, c) = t.sin_cos();
        (Vec3::new(c, s, 0.0) * 1.2, Vec3::new(-s, c, 0.0))
    })
}

pub fn trefoil() -> Result<Vec<Face>, MeshError> {
    tube::<12>(96, 0.23, |t| {
        let (s, c) = t.sin_cos();
        let (s2, c2) = (2.0 * t).sin_cos();
        let (s3, c3) = (3.0 * t).sin_cos();
        let center = Vec3::new(s + 2.0 * s2, c - 2.0 * c2, -s3) * 0.46;
        let tangent = Vec3::new(c + 4.0 * c2, -s + 4.0 * s2, -3.0 * c3);
        (center, tangent)
    })
}

// Sweep a circular cross section along a closed curve and join adjacent rings.
fn tube<const SIDES: usize>(
    count: usize,
    radius: f32,
    path: impl Fn(f32) -> (Vec3, Vec3),
) -> Result<Vec<Face>, MeshError> {
    let mut rings: Vec<[Vec3; SIDES]> = Vec::with_capacity(count);
    for i in 0..count {
        let (center, tangent) = path(TAU * i as f32 / count as f32);
        let tangent = tangent.try_normalize().expect("regular curve");
        // Both paths have a nonzero tangent in the XY plane.
        let radial = tangent.cross(Vec3::Z).try_normalize().unwrap();
        let up = radial.cross(tangent);
        rings.push(std::array::from_fn(|j| {
            let (s, c) = (TAU * j as f32 / SIDES as f32).sin_cos();
            center + (radial * c + up * s) * radius
        }));
    }

    let mut faces = Vec::with_capacity(count * SIDES);
    for i in 0..count {
        let a = &rings[i];
        let b = &rings[(i + 1) % count];
        for j in 0..SIDES {
            let next = (j + 1) % SIDES;
            faces.push(Face::new([a[j], b[j], b[next], a[next]])?);
        }
    }
    Ok(faces)
}
