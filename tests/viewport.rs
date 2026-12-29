use std::f32::consts::FRAC_PI_2;

use ascirox::camera::{CameraProjection, Perspective};
use ascirox::math::Point;
use ascirox::renderer::{Viewport, ViewportError};

#[test]
fn default_cells_are_half_as_wide_as_they_are_tall() {
    let grid = Viewport::new(120, 40).unwrap();
    assert_eq!((grid.width(), grid.height()), (120, 40));
    assert_eq!(grid.cell_aspect(), 0.5);
    assert_eq!(grid.aspect_ratio(), 1.5);
    assert_eq!(Viewport::with_cell_aspect(120, 40, 8.0 / 16.0), Ok(grid));
}

#[test]
fn grids_with_equal_physical_proportions_produce_the_same_projection() {
    let tall_cells = Viewport::new(120, 40).unwrap();
    let square_cells = Viewport::with_cell_aspect(60, 40, 1.0).unwrap();
    let lens = |grid: Viewport| Perspective::new(FRAC_PI_2, grid.aspect_ratio(), 1.0, 5.0).unwrap();
    assert_eq!(lens(tall_cells), lens(square_cells));
    let clip = (lens(tall_cells).projection() * Point::new(3.0, 2.0, -2.0)).to_vec4();
    assert!((clip.x - clip.w).abs() < 1e-6);
    assert!((clip.y - clip.w).abs() < 1e-6);
}

#[test]
fn custom_cell_proportions_work_in_portrait_orientation() {
    let grid = Viewport::with_cell_aspect(40, 80, 9.0 / 16.0).unwrap();
    assert_eq!(grid.aspect_ratio(), 9.0 / 32.0);
    assert_eq!(Viewport::new(1, 1).unwrap().aspect_ratio(), 0.5);
}

#[test]
fn construction_identifies_invalid_dimensions_and_cell_aspects() {
    assert_eq!(Viewport::new(0, 1), Err(ViewportError::ZeroWidth));
    assert_eq!(Viewport::new(1, 0), Err(ViewportError::ZeroHeight));
    for bad in [0.0, -0.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(
            Viewport::with_cell_aspect(1, 1, bad),
            Err(ViewportError::InvalidCellAspect)
        );
    }
}

#[test]
fn the_final_aspect_must_fit_even_when_inputs_are_valid() {
    let tiny = f32::from_bits(1);
    for (width, height, aspect) in [(2, 1, f32::MAX), (1, 2, tiny)] {
        assert_eq!(
            Viewport::with_cell_aspect(width, height, aspect),
            Err(ViewportError::UnrepresentableAspectRatio)
        );
    }
    for aspect in [tiny, f32::MAX] {
        let grid = Viewport::with_cell_aspect(2, 2, aspect).unwrap();
        assert_eq!(grid.aspect_ratio(), aspect);
    }
}
