//! Continuous cell coordinates with positive Y pointing down.

use super::{Viewport, ndc::NdcPosition};

/// Keep offsets from the viewport center. Adding half the grid size too
/// early can collapse a small triangle covering the central sample.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ScreenPosition {
    dx: f64,
    dy: f64,
    depth: f32,
}

impl ScreenPosition {
    pub(super) const fn offset(self) -> [f64; 2] {
        [self.dx, self.dy]
    }

    pub(super) fn x(self, grid: Viewport) -> f64 {
        self.dx + grid.width() as f64 * 0.5
    }

    pub(super) fn y(self, grid: Viewport) -> f64 {
        self.dy + grid.height() as f64 * 0.5
    }

    pub(super) const fn depth(self) -> f32 {
        self.depth
    }
}

impl Viewport {
    /// Scale to cell units and flip Y. The projection already accounts
    /// for the physical shape of a cell.
    pub(super) fn to_screen(self, position: NdcPosition) -> ScreenPosition {
        let [x, y, depth] = position.to_array();
        ScreenPosition {
            dx: f64::from(x) * 0.5 * self.width() as f64,
            dy: -f64::from(y) * 0.5 * self.height() as f64,
            depth,
        }
    }
}

#[cfg(test)]
mod previews;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::{Camera, Perspective};
    use crate::math::{
        ClipPosition, Direction, LocalSpace, Point, Point3, Transform, UnitQuat, Vec4, WorldSpace,
    };
    use crate::mesh::{Mesh, Triangle};
    use crate::renderer::Glyph;
    use crate::renderer::clip::{clip_segment, clip_triangle};
    use crate::renderer::framebuffer::Framebuffer;
    use crate::renderer::test_support::screen;
    use crate::renderer::triangle::rasterize_triangle;
    use std::f32::consts::FRAC_PI_2;

    #[test]
    fn corners_are_continuous_grid_boundaries_with_y_pointing_down() {
        let viewport = Viewport::new(120, 40).unwrap();
        for (x, expected_x) in [(-1.0, 0.0), (1.0, 120.0)] {
            for (y, expected_y) in [(1.0, 0.0), (-1.0, 40.0)] {
                let clip = ClipPosition::new(Vec4::new(x, y, 0.25, 1.0));
                let point = screen(viewport, clip);
                assert_eq!(
                    (point.x(viewport), point.y(viewport)),
                    (expected_x, expected_y)
                );
                assert_eq!(point.depth(), 0.25);
            }
        }
    }

    #[test]
    fn odd_dimensions_keep_half_cell_centers() {
        let center = ClipPosition::new(Vec4::new(0.0, 0.0, 0.5, 1.0));
        for (width, height) in [(1, 1), (81, 25), (120, 40)] {
            let grid = Viewport::new(width, height).unwrap();
            let point = screen(grid, center);
            assert_eq!(point.x(grid), width as f64 * 0.5);
            assert_eq!(point.y(grid), height as f64 * 0.5);
        }
    }

    #[test]
    fn normalization_preserves_fractional_positions_and_depth() {
        let clip = ClipPosition::new(Vec4::new(2.0, 1.0, 3.0, 4.0));
        for cell_aspect in [0.5, 1.0, 2.0] {
            let grid = Viewport::with_cell_aspect(121, 41, cell_aspect).unwrap();
            let point = screen(grid, clip);
            assert_eq!(
                (point.x(grid), point.y(grid), point.depth()),
                (90.75, 15.375, 0.75)
            );
        }
    }

    #[test]
    fn the_camera_corrects_physical_cell_proportions_exactly_once() {
        let grid = Viewport::new(120, 40).unwrap();
        let lens = Perspective::new(FRAC_PI_2, grid.aspect_ratio(), 1.0, 5.0).unwrap();
        let camera =
            Camera::from_pose(Point::new(0.0, 0.0, 0.0), UnitQuat::IDENTITY, lens).unwrap();
        let at = |x, y, z| screen(grid, camera.project(Point::new(x, y, z)));
        let center = at(0.0, 0.0, -2.0);
        let near = at(1.0, 1.0, -2.0);
        let far = at(1.0, 1.0, -4.0);
        let dx = near.x(grid) - center.x(grid);
        let dy = center.y(grid) - near.y(grid);
        assert!((dx * f64::from(grid.cell_aspect()) - dy).abs() < 1e-5);
        assert!((dx - 20.0).abs() < 1e-5);
        assert!((far.x(grid) - center.x(grid) - dx * 0.5).abs() < 1e-5);
        assert_eq!((near.depth(), far.depth()), (0.625, 0.9375));
    }

    #[test]
    fn projected_points_on_one_camera_ray_compete_for_the_same_cell() {
        let grid = Viewport::new(3, 3).unwrap();
        let lens = Perspective::new(FRAC_PI_2, grid.aspect_ratio(), 1.0, 5.0).unwrap();
        let camera =
            Camera::from_pose(Point::new(0.0, 0.0, 0.0), UnitQuat::IDENTITY, lens).unwrap();
        let front = Glyph::new(b'N').unwrap();
        let back = Glyph::new(b'F').unwrap();
        let mut buffer = Framebuffer::new(grid).unwrap();

        // The second segment crosses both depth planes before division by w.
        for (zs, expected) in [([-2.0, -4.0], [0.625, 0.9375]), ([-0.5, -6.0], [0.0, 1.0])] {
            let segment = zs.map(|z| camera.project(Point::new(0.0, 0.0, z)));
            let [near, far] = clip_segment(segment).unwrap().unwrap().map(|clip| {
                let point = screen(grid, clip);
                assert_eq!((point.x(grid), point.y(grid)), (1.5, 1.5));
                point.depth()
            });
            assert_eq!([near, far], expected);
            buffer.clear(Glyph::SPACE);
            assert!(buffer.write_fragment(1, 1, far, back));
            assert!(buffer.write_fragment(1, 1, near, front));
            assert!(!buffer.write_fragment(1, 1, far, back));
            assert_eq!(buffer.frame().get(1, 1), Some(front));
        }
    }

    #[test]
    fn an_indexed_triangle_crossing_near_reaches_the_same_screen_edges_in_both_modes() {
        let mesh = Mesh::new(
            vec![
                Point3::new(0.0, 0.5, 1.5),
                Point3::new(-1.5, -1.0, 0.0),
                Point3::new(1.5, -1.0, 0.0),
            ],
            vec![Triangle::new([0, 1, 2]).unwrap()],
        )
        .unwrap();
        let grid = Viewport::new(120, 40).unwrap();
        let lens = Perspective::new(FRAC_PI_2, grid.aspect_ratio(), 1.0, 2.0).unwrap();
        let camera =
            Camera::from_pose(Point::new(0.0, 0.0, 3.0), UnitQuat::IDENTITY, lens).unwrap();
        let model = Transform::<LocalSpace, WorldSpace>::translation(Direction::new(0.0, 0.0, 1.0))
            .unwrap();
        let mvp = camera.view_projection() * model;
        let [a, b, c] = mesh.triangle_positions(0).unwrap().map(|p| mvp * p);
        assert!(NdcPosition::try_from(a).is_err());
        let map = |p| screen(grid, p);
        let [left, bottom_left] = clip_segment([a, b]).unwrap().unwrap().map(map);
        let [bottom_right, right] = clip_segment([c, a]).unwrap().unwrap().map(map);
        let polygon = clip_triangle([a, b, c]).unwrap();
        assert!(polygon.triangles().map(|face| face.map(map)).eq([
            [right, left, bottom_left],
            [right, bottom_left, bottom_right],
        ]));
        for (point, x, y, depth) in [
            (left, 40.0, 20.0, 0.0),
            (right, 80.0, 20.0, 0.0),
            (bottom_left, 30.0, 30.0, 1.0),
            (bottom_right, 90.0, 30.0, 1.0),
        ] {
            assert!((point.x(grid) - x).abs() < 1e-5, "{point:?}");
            assert!((point.y(grid) - y).abs() < 1e-5, "{point:?}");
            assert_eq!(point.depth(), depth);
        }

        // The f32 field of view is close to pi/2. Use the actual projected
        // rows for the 0 and 1 depths rather than rounding them to integers.
        // Check a strip across both triangles, including their shared diagonal.
        let mut buffer = Framebuffer::new(grid).unwrap();
        let mark = Glyph::new(b'#').unwrap();
        for face in polygon.triangles() {
            rasterize_triangle(&mut buffer, face.map(map), mark);
        }
        for y in 20..30 {
            let depth =
                ((y as f64 + 0.5 - left.y(grid)) / (bottom_left.y(grid) - left.y(grid))) as f32;
            for x in 40..80 {
                assert_eq!(buffer.frame().get(x, y), Some(mark));
                assert!(!buffer.write_fragment(x, y, depth, Glyph::SPACE));
                assert!(buffer.write_fragment(x, y, depth.next_down(), Glyph::SPACE));
            }
        }
    }
}
