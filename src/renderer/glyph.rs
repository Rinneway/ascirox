use super::GlyphError;

/// A printable ASCII character occupying one terminal cell.
///
/// ```rust
/// use ascirox::renderer::Glyph;
///
/// let mark = Glyph::new(b'#').unwrap();
/// assert_eq!(Glyph::try_from('#'), Ok(mark));
/// assert!(Glyph::new(b'\n').is_err());
/// ```
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Glyph(u8);

impl Glyph {
    /// The default background character.
    pub const SPACE: Self = Self(b' ');

    /// Accepts bytes from space through tilde, inclusive.
    pub const fn new(byte: u8) -> Result<Self, GlyphError> {
        match byte {
            b' '..=b'~' => Ok(Self(byte)),
            _ => Err(GlyphError),
        }
    }

    /// Returns the ASCII byte stored in this cell.
    pub const fn as_byte(self) -> u8 {
        self.0
    }

    /// Returns the corresponding Unicode character.
    pub const fn as_char(self) -> char {
        self.0 as char
    }
}

impl TryFrom<char> for Glyph {
    type Error = GlyphError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        let byte = u8::try_from(value).map_err(|_| GlyphError)?;
        Self::new(byte)
    }
}

impl Default for Glyph {
    fn default() -> Self {
        Self::SPACE
    }
}
