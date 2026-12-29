use ascirox::renderer::{Glyph, GlyphError};

#[test]
fn every_byte_and_its_character_have_the_same_validation() {
    for byte in u8::MIN..=u8::MAX {
        let result = Glyph::new(byte);
        assert_eq!(Glyph::try_from(char::from(byte)), result);
        if (32..=126).contains(&byte) {
            let glyph = result.unwrap();
            assert_eq!(glyph.as_byte(), byte);
            assert_eq!(glyph.as_char(), char::from(byte));
        } else {
            assert_eq!(result, Err(GlyphError));
        }
    }
}

#[test]
fn unicode_characters_cannot_be_truncated_to_printable_bytes() {
    // The low byte of U+0123 is the ASCII code for '#'.
    for character in ['\u{0123}', '\u{2588}', '\u{1F600}', char::MAX] {
        assert_eq!(Glyph::try_from(character), Err(GlyphError));
    }
}

#[test]
fn a_cell_uses_one_byte_and_defaults_to_space() {
    assert_eq!(size_of::<Glyph>(), 1);
    assert_eq!(Glyph::default(), Glyph::SPACE);
    assert_eq!(Glyph::SPACE.as_byte(), b' ');
}
