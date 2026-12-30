use ascirox::renderer::{Glyph, GlyphRamp, GlyphRampError};

#[test]
fn default_ramp_matches_the_rotation_demo() {
    let ramp = GlyphRamp::default();
    let expected = b":-=+*ox%#@";
    assert_eq!(ramp.glyphs().len(), expected.len());
    for (i, &byte) in expected.iter().enumerate() {
        let brightness = i as f32 / (expected.len() - 1) as f32;
        assert_eq!(ramp.sample(brightness), Some(Glyph::new(byte).unwrap()));
    }
}

#[test]
fn the_ramp_owns_its_glyphs_and_preserves_spaces_and_repetitions() {
    let ramp = {
        let text = String::from("@@. ");
        GlyphRamp::new(&text).unwrap()
    };
    let bytes: Vec<_> = ramp.glyphs().iter().map(|g| g.as_byte()).collect();
    assert_eq!(bytes, b"@@. ");
    assert_eq!(ramp.sample(0.0), ramp.sample(0.33));
    assert_eq!(ramp.sample(1.0), Some(Glyph::SPACE));
}

#[test]
fn invalid_input_reports_the_first_bad_byte() {
    assert_eq!(GlyphRamp::new(""), Err(GlyphRampError::Empty));
    for (text, index) in [
        ("\0", 0),
        ("~\n\t", 1),
        (" .\x7f", 2),
        ("#@+░", 3),
        ("\u{0123}", 0),
    ] {
        assert_eq!(
            GlyphRamp::new(text),
            Err(GlyphRampError::InvalidGlyph { index })
        );
    }
}

#[test]
fn every_printable_ascii_character_is_valid_on_its_own() {
    for byte in b' '..=b'~' {
        let ramp = GlyphRamp::new(&char::from(byte).to_string()).unwrap();
        for brightness in [f32::MIN, 0.0, 0.5, 1.0, f32::MAX] {
            assert_eq!(ramp.sample(brightness), Some(Glyph::new(byte).unwrap()));
        }
    }
}

#[test]
fn samples_clamp_to_the_endpoints_and_half_steps_round_up() {
    let ramp = GlyphRamp::new(" .#").unwrap();
    for (brightness, expected) in [
        (f32::MIN, b' '),
        (0.25_f32.next_down(), b' '),
        (0.25, b'.'),
        (0.75_f32.next_down(), b'.'),
        (0.75, b'#'),
        (f32::MAX, b'#'),
    ] {
        assert_eq!(ramp.sample(brightness), Some(Glyph::new(expected).unwrap()));
    }
}

#[test]
fn sampling_does_not_round_to_a_half_step_before_picking_the_index() {
    let ramp = GlyphRamp::new("012345").unwrap();
    // The nearest f32 to 0.7 lies just below the boundary between 3 and 4.
    let below = 0.7_f32;
    assert_eq!(ramp.sample(below).unwrap().as_byte(), b'3');
    assert_eq!(ramp.sample(below.next_up()).unwrap().as_byte(), b'4');
}

#[test]
fn non_finite_brightness_has_no_glyph_even_for_a_single_shade() {
    for text in ["@", " .#"] {
        let ramp = GlyphRamp::new(text).unwrap();
        for brightness in [f32::NAN, f32::NEG_INFINITY, f32::INFINITY] {
            assert_eq!(ramp.sample(brightness), None);
        }
    }
}
