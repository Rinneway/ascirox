use ascirox::lighting::{DirectionalLight, LightingError};
use ascirox::math::{Direction, Normal, Vec3, WorldSpace};
use ascirox::renderer::GlyphRamp;

fn front() -> Normal<WorldSpace> {
    Normal::try_from_edges(Direction::new(1.0, 0.0, 0.0), Direction::new(0.0, 1.0, 0.0)).unwrap()
}

#[test]
fn direction_points_from_the_surface_toward_the_light() {
    let normal = front();
    for (direction, expected) in [
        (Direction::new(0.0, 0.0, 2.0), 1.0),
        (Direction::new(4.0, 0.0, 3.0), 0.6),
        (Direction::new(0.0, 1.0, 0.0), 0.0),
        (Direction::new(0.0, 0.0, -1.0), 0.0),
    ] {
        let light = DirectionalLight::new(direction, 0.0).unwrap();
        assert_eq!(light.brightness(normal), expected);
    }
}

#[test]
fn ambient_sets_the_floor_and_leaves_room_for_diffuse_light() {
    let normal = front();
    for ambient in [0.0, 0.2, 0.5, 1.0] {
        let light = DirectionalLight::new(Direction::new(4.0, 0.0, 3.0), ambient).unwrap();
        assert_eq!(light.ambient(), ambient);
        assert!((light.brightness(normal) - (ambient + (1.0 - ambient) * 0.6)).abs() < 1e-6);
        for (z, expected) in [(-1.0, ambient), (1.0, 1.0)] {
            let light = DirectionalLight::new(Direction::new(0.0, 0.0, z), ambient).unwrap();
            assert_eq!(light.brightness(normal), expected);
        }
    }
}

#[test]
fn ambient_and_diffuse_are_combined_before_rounding() {
    let normal = Normal::try_from_edges(
        Direction::new(0.0, 0.0, 1.0),
        Direction::new(1.0, -1.0, 0.0),
    )
    .unwrap();
    let light = DirectionalLight::new(Direction::new(1.0, 1.0, 0.0), 0.2).unwrap();
    // Rounding the dot product to f32 first loses one step of brightness.
    assert_eq!(light.brightness(normal), 1.0);
}

#[test]
fn direction_is_normalized_even_at_extreme_magnitudes() {
    for scale in [f32::from_bits(1), f32::MIN_POSITIVE, 1.0, f32::MAX] {
        let light = DirectionalLight::new(Direction::new(scale, 0.0, scale), 0.0).unwrap();
        let expected = std::f32::consts::FRAC_1_SQRT_2;
        assert_eq!(
            light.direction().to_vec3(),
            Vec3::new(expected, 0.0, expected)
        );
        assert_eq!(light.brightness(front()), expected);
    }
}

#[test]
fn invalid_directions_are_rejected_even_in_full_ambient_light() {
    for direction in [
        Direction::new(0.0, -0.0, 0.0),
        Direction::new(f32::NAN, 1.0, 0.0),
        Direction::new(1.0, f32::INFINITY, 0.0),
        Direction::new(1.0, 0.0, f32::NEG_INFINITY),
    ] {
        assert_eq!(
            DirectionalLight::new(direction, 1.0),
            Err(LightingError::InvalidDirection)
        );
    }
}

#[test]
fn ambient_must_be_finite_and_in_the_unit_interval() {
    for ambient in [
        0.0_f32.next_down(),
        1.0_f32.next_up(),
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
    ] {
        assert_eq!(
            DirectionalLight::new(Direction::new(1.0, 0.0, 0.0), ambient),
            Err(LightingError::InvalidAmbient)
        );
    }
}

#[test]
fn reversing_the_winding_changes_the_sampled_glyph() {
    let x = Direction::new(1.0, 0.0, 0.0);
    let y = Direction::new(0.0, 1.0, 0.0);
    let light = DirectionalLight::new(Direction::new(0.0, 0.0, 1.0), 0.5).unwrap();
    let ramp = GlyphRamp::new(" .#").unwrap();
    for (a, b, glyph) in [(x, y, '#'), (y, x, '.')] {
        let normal = Normal::try_from_edges(a, b).unwrap();
        assert_eq!(
            ramp.sample(light.brightness(normal)).unwrap().as_char(),
            glyph
        );
    }
}
