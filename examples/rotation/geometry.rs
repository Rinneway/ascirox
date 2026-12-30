use std::f32::consts::TAU;

use ascirox::math::{Point3, Vec3};
use ascirox::mesh::{Mesh, MeshError, Triangle};

pub(super) fn push_quad(
    triangles: &mut Vec<Triangle>,
    [a, b, c, d]: [u32; 4],
) -> Result<(), MeshError> {
    triangles.push(Triangle::new([a, b, c])?);
    triangles.push(Triangle::new([a, c, d])?);
    Ok(())
}

pub fn cube() -> Result<Mesh, MeshError> {
    let r = 0.94;
    let positions = vec![
        Point3::new(-r, -r, -r),
        Point3::new(r, -r, -r),
        Point3::new(r, r, -r),
        Point3::new(-r, r, -r),
        Point3::new(-r, -r, r),
        Point3::new(r, -r, r),
        Point3::new(r, r, r),
        Point3::new(-r, r, r),
    ];

    // Counterclockwise as seen from outside the cube.
    let faces = [
        [1, 2, 6, 5], // +X
        [4, 7, 3, 0], // -X
        [3, 7, 6, 2], // +Y
        [1, 5, 4, 0], // -Y
        [4, 5, 6, 7], // +Z
        [3, 2, 1, 0], // -Z
    ];
    let mut triangles = Vec::with_capacity(2 * faces.len());
    for face in faces {
        push_quad(&mut triangles, face)?;
    }
    Mesh::new(positions, triangles)
}

pub fn torus() -> Result<Mesh, MeshError> {
    tube(48, 16, 0.46, |t| {
        let (s, c) = t.sin_cos();
        (Vec3::new(c, s, 0.0) * 1.2, Vec3::new(-s, c, 0.0))
    })
}

pub fn trefoil() -> Result<Mesh, MeshError> {
    tube(96, 12, 0.23, |t| {
        let (s, c) = t.sin_cos();
        let (s2, c2) = (2.0 * t).sin_cos();
        let (s3, c3) = (3.0 * t).sin_cos();
        let center = Vec3::new(s + 2.0 * s2, c - 2.0 * c2, -s3) * 0.46;
        let tangent = Vec3::new(c + 4.0 * c2, -s + 4.0 * s2, -3.0 * c3);
        (center, tangent)
    })
}

// Sweep a circular cross section along a closed curve and join adjacent rings.
fn tube(
    rings: u32,
    sides: u32,
    radius: f32,
    path: impl Fn(f32) -> (Vec3, Vec3),
) -> Result<Mesh, MeshError> {
    let count = (rings * sides) as usize;
    let mut positions = Vec::with_capacity(count);
    let mut triangles = Vec::with_capacity(2 * count);
    for i in 0..rings {
        let (center, tangent) = path(TAU * i as f32 / rings as f32);
        let tangent = tangent.try_normalize().expect("regular curve");
        // Both paths have a nonzero tangent in the XY plane.
        let radial = tangent.cross(Vec3::Z).try_normalize().unwrap();
        let up = radial.cross(tangent);

        // Wrap both indices so the seams reuse the first ring and side.
        let a = i * sides;
        let b = (i + 1) % rings * sides;
        for j in 0..sides {
            let (s, c) = (TAU * j as f32 / sides as f32).sin_cos();
            let point = center + (radial * c + up * s) * radius;
            positions.push(Point3::new(point.x, point.y, point.z));

            let next = (j + 1) % sides;
            push_quad(&mut triangles, [a + j, b + j, b + next, a + next])?;
        }
    }
    Mesh::new(positions, triangles)
}
