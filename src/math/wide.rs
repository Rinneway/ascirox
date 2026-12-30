//! Shared operations that keep intermediate results in double precision.

use super::Vec3;

// Neumaier summation retains small contributions when large terms cancel.
pub(super) fn sum(terms: impl IntoIterator<Item = f64>) -> f64 {
    let mut total = 0.0_f64;
    let mut correction = 0.0;
    for term in terms {
        let next = total + term;
        correction += if total.abs() >= term.abs() {
            (total - next) + term
        } else {
            (term - next) + total
        };
        total = next;
    }
    total + correction
}

pub(crate) fn length_squared([x, y, z]: [f64; 3]) -> f64 {
    x * x + y * y + z * z
}

pub(crate) fn try_normalize(v: [f64; 3]) -> Option<[f64; 3]> {
    let length = length_squared(v).sqrt();
    (length > 0.0 && length.is_finite()).then(|| v.map(|component| component / length))
}

pub(crate) fn cross([ax, ay, az]: [f64; 3], [bx, by, bz]: [f64; 3]) -> [f64; 3] {
    [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx]
}

// Expand (b - a) x (c - a) before subtracting coordinates so a small
// offset survives even when the other corners are far from the origin.
pub(super) fn triangle_area_terms(points: [Vec3; 3]) -> [[f64; 6]; 3] {
    let [a, b, c] = points.map(Vec3::to_f64_array);
    [(1, 2), (2, 0), (0, 1)].map(|(i, j)| {
        [
            a[i] * b[j],
            -a[j] * b[i],
            b[i] * c[j],
            -b[j] * c[i],
            c[i] * a[j],
            -c[j] * a[i],
        ]
    })
}

pub(crate) fn are_collinear(points: [Vec3; 3]) -> bool {
    triangle_area_terms(points).into_iter().all(sums_to_zero)
}

pub(crate) fn sums_to_zero<const N: usize>(products: [f64; N]) -> bool {
    // FastTwoSum keeps the rounding error of each addition in a lower component.
    let mut parts = [0.0_f64; N];
    for (i, mut term) in products.into_iter().enumerate() {
        for part in &mut parts[..i] {
            if part.abs() > term.abs() {
                std::mem::swap(part, &mut term);
            }
            let sum = term + *part;
            *part -= sum - term;
            term = sum;
        }
        parts[i] = term;
    }
    parts == [0.0; N]
}
