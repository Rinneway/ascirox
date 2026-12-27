use std::ops::Mul;

use super::{CartesianSpace, Direction, Mat4, Vec4};

/// A right-handed rotation stored as a unit quaternion in `(x, y, z, w)` order.
///
/// Angles are in radians. In `b * a`, rotation `a` acts first. A quaternion
/// and its negative rotate directions identically.
///
/// ```
/// use ascirox::math::{Direction3, UnitQuat, Vec3};
/// use std::f32::consts::FRAC_PI_2;
///
/// let turn = UnitQuat::rotation_z(FRAC_PI_2).unwrap();
/// let rotated = turn.rotate_direction(Direction3::new(1.0, 0.0, 0.0));
/// assert!((rotated.to_vec3() - Vec3::Y).length() < 1e-6);
/// ```
///
/// Components are private to prevent invalid rotations.
///
/// ```compile_fail
/// use ascirox::math::UnitQuat;
/// let mut rotation = UnitQuat::IDENTITY;
/// rotation.w = 0.0;
/// ```
#[derive(Debug, Clone, Copy)]
pub struct UnitQuat {
    x: f32,
    y: f32,
    z: f32,
    w: f32,
}

impl UnitQuat {
    /// Leaves every direction unchanged.
    pub const IDENTITY: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    /// Normalizes finite, nonzero components. The scalar component comes last.
    pub fn try_new(x: f32, y: f32, z: f32, w: f32) -> Option<Self> {
        let components = [x, y, z, w];
        if components == [0.0; 4] || !components.iter().all(|v| v.is_finite()) {
            return None;
        }
        Some(Self::normalized(components.map(f64::from)))
    }

    /// Rotates around an axis of any nonzero length, expressed in the basis
    /// where the rotation will be applied. Rejects non-finite input.
    pub fn try_from_axis_angle<S: CartesianSpace>(
        axis: Direction<S>,
        radians: f32,
    ) -> Option<Self> {
        let axis = axis.to_vec3();
        let [x, y, z] = [axis.x, axis.y, axis.z].map(f64::from);
        let length = (x * x + y * y + z * z).sqrt();
        if length == 0.0 || !length.is_finite() {
            return None;
        }
        let (sin, cos) = half_angle(radians)?;
        let factor = sin / length;
        Some(Self::normalized([x * factor, y * factor, z * factor, cos]))
    }

    /// Rotates around positive X. Returns `None` for a non-finite angle.
    pub fn rotation_x(radians: f32) -> Option<Self> {
        let (s, c) = half_angle(radians)?;
        Some(Self::normalized([s, 0.0, 0.0, c]))
    }

    /// Rotates around positive Y. Returns `None` for a non-finite angle.
    pub fn rotation_y(radians: f32) -> Option<Self> {
        let (s, c) = half_angle(radians)?;
        Some(Self::normalized([0.0, s, 0.0, c]))
    }

    /// Rotates around positive Z. Returns `None` for a non-finite angle.
    pub fn rotation_z(radians: f32) -> Option<Self> {
        let (s, c) = half_angle(radians)?;
        Some(Self::normalized([0.0, 0.0, s, c]))
    }

    /// Applies rotations about the fixed X, Y, Z axes in that order.
    /// Equivalent to `qz * qy * qx`. Returns `None` for any non-finite angle.
    pub fn from_euler(x: f32, y: f32, z: f32) -> Option<Self> {
        let (sx, cx) = half_angle(x)?;
        let (sy, cy) = half_angle(y)?;
        let (sz, cz) = half_angle(z)?;
        // Expand the product to avoid rounding the intermediate rotation to f32.
        Some(Self::normalized([
            sx * cy * cz - cx * sy * sz,
            cx * sy * cz + sx * cy * sz,
            cx * cy * sz - sx * sy * cz,
            cx * cy * cz + sx * sy * sz,
        ]))
    }

    /// Returns the conjugate, which undoes the rotation.
    pub const fn inverse(self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: self.w,
        }
    }

    /// Returns a copy of the components in `[x, y, z, w]` order.
    pub const fn to_array(self) -> [f32; 4] {
        [self.x, self.y, self.z, self.w]
    }

    /// Returns a homogeneous rotation matrix with no translation.
    pub fn to_mat4(self) -> Mat4 {
        let [x, y, z, w] = self.to_array().map(f64::from);
        // Account for the final rounding of the stored components to f32.
        let s = 2.0 / (x * x + y * y + z * z + w * w);
        let columns = [
            [
                1.0 - s * (y * y + z * z),
                s * (x * y + w * z),
                s * (x * z - w * y),
            ],
            [
                s * (x * y - w * z),
                1.0 - s * (x * x + z * z),
                s * (y * z + w * x),
            ],
            [
                s * (x * z + w * y),
                s * (y * z - w * x),
                1.0 - s * (x * x + y * y),
            ],
        ];
        let [a, b, c] = columns.map(|[x, y, z]| Vec4::new(x as f32, y as f32, z as f32, 0.0));
        Mat4::from_cols([a, b, c, Vec4::new(0.0, 0.0, 0.0, 1.0)])
    }

    /// Rotates a displacement within its coordinate space. For a batch of
    /// directions, compute [Self::to_mat4] once and reuse it.
    pub fn rotate_direction<S: CartesianSpace>(self, direction: Direction<S>) -> Direction<S> {
        let rotated = self.to_mat4() * Vec4::direction(direction);
        Direction::new(rotated.x, rotated.y, rotated.z)
    }

    // Callers supply finite, nonzero inputs or products of unit quaternions.
    fn normalized(q: [f64; 4]) -> Self {
        let length = q.iter().map(|v| v * v).sum::<f64>().sqrt();
        debug_assert!(length.is_finite() && length > 0.0);
        let [x, y, z, w] = q.map(|v| (v / length) as f32);
        Self { x, y, z, w }
    }
}

impl Mul for UnitQuat {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        let [ax, ay, az, aw] = self.to_array().map(f64::from);
        let [bx, by, bz, bw] = rhs.to_array().map(f64::from);
        // Renormalize the Hamilton product to limit drift over repeated rotations.
        Self::normalized([
            aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw,
            aw * bw - ax * bx - ay * by - az * bz,
        ])
    }
}

fn half_angle(radians: f32) -> Option<(f64, f64)> {
    radians
        .is_finite()
        .then(|| (0.5 * f64::from(radians)).sin_cos())
}
