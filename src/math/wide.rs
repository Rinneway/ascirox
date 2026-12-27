//! Three-component operations that keep intermediate results in double precision.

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
