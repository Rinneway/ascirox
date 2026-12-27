use std::ops::Mul;

use super::Vec4;

/// A 4 by 4 matrix stored as four columns. Vectors multiply on the right.
///
/// In `translation * rotation * scale * v`, scale acts first. A raw matrix
/// can change `w`, so it operates on homogeneous vectors only.
///
/// ```compile_fail
/// use ascirox::math::{Mat4, Point3};
/// let _ = Mat4::IDENTITY * Point3::new(1.0, 2.0, 3.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat4 {
    columns: [Vec4; 4],
}

impl Mat4 {
    /// The multiplicative identity.
    pub const IDENTITY: Self = Self::from_cols([
        Vec4::new(1.0, 0.0, 0.0, 0.0),
        Vec4::new(0.0, 1.0, 0.0, 0.0),
        Vec4::new(0.0, 0.0, 1.0, 0.0),
        Vec4::new(0.0, 0.0, 0.0, 1.0),
    ]);

    /// Builds a matrix from its columns, ordered left to right.
    pub const fn from_cols(columns: [Vec4; 4]) -> Self {
        Self { columns }
    }

    /// Returns the four columns, ordered left to right.
    pub const fn to_cols(self) -> [Vec4; 4] {
        self.columns
    }

    /// Exchanges the rows and columns.
    pub const fn transpose(self) -> Self {
        let [a, b, c, d] = self.columns;
        Self::from_cols([
            Vec4::new(a.x, b.x, c.x, d.x),
            Vec4::new(a.y, b.y, c.y, d.y),
            Vec4::new(a.z, b.z, c.z, d.z),
            Vec4::new(a.w, b.w, c.w, d.w),
        ])
    }

    /// Returns the determinant, or NaN for non-finite input. Numerically
    /// singular matrices are treated as having a zero determinant.
    ///
    /// The result can overflow or underflow when rounded to `f32`.
    /// Use [Self::try_inverse] to test whether an inverse can be computed.
    pub fn determinant(self) -> f32 {
        if !self.is_finite() {
            return f32::NAN;
        }
        let Some(lu) = Lu::factor(self) else {
            return 0.0;
        };
        let mut det = lu.sign;
        for (i, row) in lu.rows.iter().enumerate() {
            det *= row[i];
        }
        det as f32
    }

    /// Inverts a finite matrix using partial pivoting in double precision.
    /// Returns `None` if a pivot is indistinguishable from roundoff or
    /// the inverse overflows `f32`.
    pub fn try_inverse(self) -> Option<Self> {
        if !self.is_finite() {
            return None;
        }
        let lu = Lu::factor(self)?;
        // Column i solves A x = e_i, where e_i is a column of the identity.
        let inverse = Self::from_cols(std::array::from_fn(|i| lu.solve_basis(i)));
        inverse.is_finite().then_some(inverse)
    }

    pub(super) fn is_finite(&self) -> bool {
        self.columns
            .iter()
            .all(|v| v.x.is_finite() && v.y.is_finite() && v.z.is_finite() && v.w.is_finite())
    }
}

fn components(v: Vec4) -> [f64; 4] {
    [v.x, v.y, v.z, v.w].map(f64::from)
}

fn dot(row: Vec4, column: Vec4) -> f32 {
    // Neumaier summation retains small contributions when large terms cancel.
    let mut sum = 0.0_f64;
    let mut correction = 0.0;
    for (a, b) in components(row).into_iter().zip(components(column)) {
        let product = a * b;
        let next = sum + product;
        correction += if sum.abs() >= product.abs() {
            (sum - next) + product
        } else {
            (product - next) + sum
        };
        sum = next;
    }
    (sum + correction) as f32
}

impl Mul<Vec4> for Mat4 {
    type Output = Vec4;

    fn mul(self, rhs: Vec4) -> Vec4 {
        let [x, y, z, w] = self.transpose().columns.map(|row| dot(row, rhs));
        Vec4::new(x, y, z, w)
    }
}

impl Mul for Mat4 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self::from_cols(rhs.columns.map(|column| self * column))
    }
}

// P A = L U. The lower triangle holds the multipliers of L (unit diagonal),
// while the diagonal and upper triangle hold U. Only this workspace uses rows.
struct Lu {
    rows: [[f64; 4]; 4],
    permutation: [usize; 4],
    sign: f64,
}

impl Lu {
    fn factor(matrix: Mat4) -> Option<Self> {
        let mut rows = matrix.transpose().columns.map(components);
        // Track the magnitudes contributing to each entry before cancellation.
        // Allow for rounding in the division and updates at each of four pivots.
        const PIVOT_TOLERANCE: f64 = 8.0 * f64::EPSILON;
        let mut scales = rows.map(|row| row.map(f64::abs));
        let mut permutation = [0, 1, 2, 3];
        let mut sign = 1.0;
        for k in 0..4 {
            let mut pivot = k;
            for i in k + 1..4 {
                if rows[i][k].abs() > rows[pivot][k].abs() {
                    pivot = i;
                }
            }
            if rows[pivot][k].abs() <= PIVOT_TOLERANCE * scales[pivot][k] {
                return None;
            }
            if pivot != k {
                rows.swap(k, pivot);
                scales.swap(k, pivot);
                permutation.swap(k, pivot);
                sign = -sign;
            }
            let pivot_row = rows[k];
            let pivot_scale = scales[k];
            for (row, scale) in rows[k + 1..].iter_mut().zip(&mut scales[k + 1..]) {
                row[k] /= pivot_row[k];
                // Both the numerator and the pivot affect the multiplier.
                let factor_scale = (scale[k] + row[k].abs() * pivot_scale[k]) / pivot_row[k].abs();
                for j in k + 1..4 {
                    row[j] -= row[k] * pivot_row[j];
                    scale[j] += row[k].abs() * pivot_scale[j] + factor_scale * pivot_row[j].abs();
                }
            }
        }
        Some(Self {
            rows,
            permutation,
            sign,
        })
    }

    fn solve_basis(&self, column: usize) -> Vec4 {
        let mut x = self.permutation.map(|i| f64::from(i == column));
        // Forward substitution in L, then backward substitution in U.
        for i in 0..4 {
            for j in 0..i {
                x[i] -= self.rows[i][j] * x[j];
            }
        }
        for i in (0..4).rev() {
            for j in i + 1..4 {
                x[i] -= self.rows[i][j] * x[j];
            }
            x[i] /= self.rows[i][i];
        }
        let [x, y, z, w] = x.map(|v| v as f32);
        Vec4::new(x, y, z, w)
    }
}
