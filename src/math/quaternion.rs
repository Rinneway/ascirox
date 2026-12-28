use std::ops::Mul;

use super::{CartesianSpace, Direction, Mat4, Vec3, Vec4, wide};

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
        let axis = axis.to_vec3().to_f64_array();
        let length = wide::length_squared(axis).sqrt();
        if length == 0.0 || !length.is_finite() {
            return None;
        }
        let (sin, cos) = half_angle(radians)?;
        let factor = sin / length;
        let [x, y, z] = axis;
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
        let [a, b, c] = self.scaled_axes(Vec3::ONE);
        Mat4::from_cols([a, b, c, Vec4::new(0.0, 0.0, 0.0, 1.0)])
    }

    fn rotation_columns(self) -> [[f64; 3]; 3] {
        let [x, y, z, w] = self.to_array().map(f64::from);
        let [xx, yy, zz, ww] = [x, y, z, w].map(|v| v * v);
        // Sum the signed squares before dividing. Subtracting a rounded
        // ratio from 1 loses small diagonal entries near a quarter turn.
        let norm_squared = wide::sum([xx, yy, zz, ww]);
        let columns = [
            [
                wide::sum([ww, xx, -yy, -zz]),
                2.0 * (x * y + w * z),
                2.0 * (x * z - w * y),
            ],
            [
                2.0 * (x * y - w * z),
                wide::sum([ww, -xx, yy, -zz]),
                2.0 * (y * z + w * x),
            ],
            [
                2.0 * (x * z + w * y),
                2.0 * (y * z - w * x),
                wide::sum([ww, -xx, -yy, zz]),
            ],
        ];
        columns.map(|column| column.map(|value| value / norm_squared))
    }

    pub(super) fn scaled_axes(self, factors: Vec3) -> [Vec4; 3] {
        let columns = self.rotation_columns();
        let factors = factors.to_f64_array();
        std::array::from_fn(|i| {
            let [x, y, z] = columns[i].map(|v| (v * factors[i]) as f32);
            Vec4::new(x, y, z, 0.0)
        })
    }

    /// Rotates a displacement in its own space. The rotation coefficients
    /// stay in double precision until the result is rounded to `f32`.
    pub fn rotate_direction<S: CartesianSpace>(self, direction: Direction<S>) -> Direction<S> {
        let [a, b, c] = self.rotation_columns();
        let [x, y, z] = direction.to_vec3().to_f64_array();
        let [rx, ry, rz] =
            std::array::from_fn(|i| wide::sum([a[i] * x, b[i] * y, c[i] * z]) as f32);
        Direction::new(rx, ry, rz)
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
            wide::sum([aw * bx, ax * bw, ay * bz, -az * by]),
            wide::sum([aw * by, -ax * bz, ay * bw, az * bx]),
            wide::sum([aw * bz, ax * by, -ay * bx, az * bw]),
            wide::sum([aw * bw, -ax * bx, -ay * by, -az * bz]),
        ])
    }
}

fn half_angle(radians: f32) -> Option<(f64, f64)> {
    radians
        .is_finite()
        .then(|| (0.5 * f64::from(radians)).sin_cos())
}
