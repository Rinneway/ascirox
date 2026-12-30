//! Rotate a hypercube in the XW plane and project its edges into 3D.

use std::f32::consts::TAU;

use ascirox::math::{Point3, Vec3};
use ascirox::mesh::{Mesh, MeshError, Triangle};

use super::geometry::push_quad;

const DISTANCE: f64 = 3.4;
const SCALE: f64 = 0.675;
const RADIUS: f32 = 0.096;
const SIDES: usize = 8;
const EDGE_COUNT: usize = 32;

fn project(angle: f32) -> [Vec3; 16] {
    let (s, c) = f64::from(angle).sin_cos();
    std::array::from_fn(|i| {
        // Each bit selects the sign of one independent spatial coordinate.
        let sign = |bit| if i & bit == 0 { -1.0 } else { 1.0 };
        let (x, y, z, w) = (sign(1), sign(2), sign(4), sign(8));
        let (x, w) = (x * c - w * s, x * s + w * c);
        // Project from (0, 0, 0, DISTANCE) onto w = 0. The rotated
        // |w| never exceeds sqrt(2), so the denominator stays positive.
        let scale = SCALE * DISTANCE / (DISTANCE - w);
        Vec3::new((x * scale) as f32, (y * scale) as f32, (z * scale) as f32)
    })
}

fn edges() -> impl Iterator<Item = (usize, usize)> {
    // Flip exactly one bit, always from zero to one to visit each edge once.
    (0..16).flat_map(|i| {
        [1, 2, 4, 8]
            .into_iter()
            .filter_map(move |bit| (i & bit == 0).then_some((i, i | bit)))
    })
}

pub(super) fn mesh(angle: f32) -> Result<Mesh, MeshError> {
    let corners = project(angle);
    let circle: [_; SIDES] = std::array::from_fn(|i| (TAU * i as f32 / SIDES as f32).sin_cos());
    let mut positions = Vec::with_capacity(EDGE_COUNT * (2 * SIDES + 2));
    let mut triangles = Vec::with_capacity(EDGE_COUNT * 4 * SIDES);
    for (i, j) in edges() {
        let (a, b) = (corners[i], corners[j]);
        // Give each projected edge a thin, lit surface with pointed caps.
        let axis = (b - a)
            .try_normalize()
            .expect("distinct projected endpoints");
        let reference = if axis.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
        let right = axis.cross(reference).try_normalize().unwrap();
        let up = axis.cross(right);
        let base = positions.len() as u32;
        let point = |v: Vec3| Point3::new(v.x, v.y, v.z);
        positions.push(point(a - axis * RADIUS));
        positions.push(point(b + axis * RADIUS));
        for (side, (s, c)) in circle.into_iter().enumerate() {
            let offset = (right * c + up * s) * RADIUS;
            positions.push(point(a + offset));
            positions.push(point(b + offset));

            let here = base + 2 + 2 * side as u32;
            let next = base + 2 + 2 * ((side + 1) % SIDES) as u32;
            push_quad(&mut triangles, [here, next, next + 1, here + 1])?;
            triangles.push(Triangle::new([base, next, here])?);
            triangles.push(Triangle::new([base + 1, here + 1, next + 1])?);
        }
    }
    Mesh::new(positions, triangles)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::f32::consts::{FRAC_PI_2, PI};

    use super::*;

    #[test]
    fn each_corner_has_four_distinct_neighbors_one_coordinate_away() {
        let mut degree = [0; 16];
        let mut seen = HashSet::new();
        for (a, b) in edges() {
            assert_eq!((a ^ b).count_ones(), 1);
            assert!(seen.insert((a.min(b), a.max(b))));
            degree[a] += 1;
            degree[b] += 1;
        }
        assert_eq!(seen.len(), 32);
        assert_eq!(degree, [4; 16]);
    }

    #[test]
    fn projection_starts_with_two_concentric_cubes_and_swaps_depth_with_x() {
        let start = project(0.0);
        let quarter = project(FRAC_PI_2);
        let half = project(PI);
        let ratio = ((DISTANCE + 1.0) / (DISTANCE - 1.0)) as f32;
        for i in 0..8 {
            assert!((start[i + 8] - start[i] * ratio).length() < 1e-6);
        }
        // At a quarter turn (x, w) becomes (-w, x).
        assert!((quarter[1] - start[9]).length() < 1e-6);
        assert!((quarter[8] - start[0]).length() < 1e-6);
        for i in 0..16 {
            assert!((half[i] - start[i ^ 0b1001]).length() < 1e-6);
        }
    }
}
