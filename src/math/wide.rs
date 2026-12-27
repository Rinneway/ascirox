//! Three-component operations that keep intermediate results in double precision.

use super::Vec3;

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

// A triangle has zero area exactly when all three projected areas vanish.
// Expand each determinant before subtracting coordinates so a small offset
// survives even when the other corners are far from the origin.
pub(crate) fn are_collinear(points: [Vec3; 3]) -> bool {
    let [a, b, c] = points.map(Vec3::to_f64_array);
    [(0, 1), (1, 2), (2, 0)].into_iter().all(|(i, j)| {
        sums_to_zero([
            a[i] * b[j],
            -a[j] * b[i],
            b[i] * c[j],
            -b[j] * c[i],
            c[i] * a[j],
            -c[j] * a[i],
        ])
    })
}

fn sums_to_zero(products: [f64; 6]) -> bool {
    // Each product of two finite f32 values fits exactly in f64. FastTwoSum
    // keeps the rounding error of each addition in a lower component.
    let mut parts = [0.0_f64; 6];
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
    parts == [0.0; 6]
}
