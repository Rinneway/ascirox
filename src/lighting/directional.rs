use crate::math::{Direction, Normal, Vec3, WorldSpace};

use super::LightingError;

/// A distant light with a constant direction and an ambient brightness floor.
///
/// The direction points from the surface toward the source. A surface facing
/// the source receives full light. A surface facing away receives only the
/// ambient contribution.
///
/// ```rust
/// use ascirox::lighting::DirectionalLight;
/// use ascirox::math::{Direction, Normal};
///
/// let x = Direction::new(1.0, 0.0, 0.0);
/// let y = Direction::new(0.0, 1.0, 0.0);
/// let light = DirectionalLight::new(Direction::new(0.0, 0.0, 5.0), 0.2)?;
/// assert_eq!(light.brightness(Normal::try_from_edges(x, y).unwrap()), 1.0);
/// assert_eq!(light.brightness(Normal::try_from_edges(y, x).unwrap()), 0.2);
/// # Ok::<(), ascirox::lighting::LightingError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectionalLight {
    direction: Direction<WorldSpace>,
    ambient: f32,
}

impl DirectionalLight {
    /// Normalizes a finite, nonzero direction once. The ambient brightness
    /// must be finite and in `[0, 1]`.
    ///
    /// ```compile_fail
    /// use ascirox::lighting::DirectionalLight;
    /// use ascirox::math::Direction3;
    /// let local = Direction3::new(0.0, 0.0, 1.0);
    /// let _ = DirectionalLight::new(local, 0.2);
    /// ```
    pub fn new(direction: Direction<WorldSpace>, ambient: f32) -> Result<Self, LightingError> {
        let Vec3 { x, y, z } = direction
            .to_vec3()
            .try_normalize()
            .ok_or(LightingError::InvalidDirection)?;
        if !(0.0..=1.0).contains(&ambient) {
            return Err(LightingError::InvalidAmbient);
        }
        Ok(Self {
            direction: Direction::new(x, y, z),
            ambient,
        })
    }

    /// Returns the unit direction toward the source in world space.
    pub const fn direction(self) -> Direction<WorldSpace> {
        self.direction
    }

    /// Returns the brightness of a surface facing away from the source.
    pub const fn ambient(self) -> f32 {
        self.ambient
    }

    /// Evaluates Lambertian diffuse lighting in `[ambient, 1]`.
    ///
    /// Both the light and the surface normal must be in world space.
    ///
    /// ```compile_fail
    /// use ascirox::lighting::DirectionalLight;
    /// use ascirox::math::Normal3;
    /// fn shade_local(light: DirectionalLight, normal: Normal3) {
    ///     let _ = light.brightness(normal);
    /// }
    /// ```
    pub fn brightness(self, normal: Normal<WorldSpace>) -> f32 {
        let diffuse = normal
            .to_vec3()
            .dot_f64(self.direction.to_vec3())
            .clamp(0.0, 1.0);
        let ambient = f64::from(self.ambient);
        (ambient + (1.0 - ambient) * diffuse) as f32
    }
}
