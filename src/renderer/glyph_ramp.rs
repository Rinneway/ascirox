use super::{Glyph, GlyphRampError};

/// A sequence of ASCII shades for mapping brightness to a glyph.
///
/// The first glyph represents zero brightness and the last represents full
/// brightness. The default ramp is `:-=+*ox%#@`. Reverse the order for dark
/// text on a light background.
///
/// ```rust
/// use ascirox::renderer::{Glyph, GlyphRamp};
///
/// let ramp = GlyphRamp::new(" .#")?;
/// assert_eq!(ramp.sample(0.0), Some(Glyph::SPACE));
/// assert_eq!(ramp.sample(0.5), Some(Glyph::new(b'.')?));
/// assert_eq!(ramp.sample(1.0), Some(Glyph::new(b'#')?));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlyphRamp {
    glyphs: Box<[Glyph]>,
}

impl GlyphRamp {
    /// Copies the shades into owned storage. Spaces and repeated glyphs are
    /// preserved. Rejects empty strings and reports the byte offset of the
    /// first character outside the printable ASCII range.
    pub fn new(shades: &str) -> Result<Self, GlyphRampError> {
        if shades.is_empty() {
            return Err(GlyphRampError::Empty);
        }
        let mut glyphs = Vec::with_capacity(shades.len());
        for (index, byte) in shades.bytes().enumerate() {
            glyphs.push(Glyph::new(byte).map_err(|_| GlyphRampError::InvalidGlyph { index })?);
        }
        Ok(Self {
            glyphs: glyphs.into_boxed_slice(),
        })
    }

    /// Returns the nearest shade without allocating. Half steps round toward
    /// the higher index. Finite values are clamped to `[0, 1]`. NaN and
    /// infinities return `None`.
    pub fn sample(&self, brightness: f32) -> Option<Glyph> {
        if !brightness.is_finite() {
            return None;
        }
        // Keep values just below a half step on the correct side of the boundary.
        let last = self.glyphs.len() - 1;
        let position = f64::from(brightness.clamp(0.0, 1.0)) * last as f64;
        Some(self.glyphs[position.round() as usize])
    }

    /// Borrows all shades in their original order.
    pub fn glyphs(&self) -> &[Glyph] {
        &self.glyphs
    }
}

impl Default for GlyphRamp {
    fn default() -> Self {
        Self::new(":-=+*ox%#@").expect("the default ramp contains printable ASCII")
    }
}
