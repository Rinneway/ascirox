# Ascirox

Ascirox is a Rust library for 3D graphics in the terminal. Its geometry types
use `f32` components and `f64` intermediates for operations such as dot products
and surface normals. The library has no external dependencies.

## Points and displacements

Subtracting two points produces a displacement. Adding that displacement to
the starting point recovers the destination. When encoded in homogeneous
coordinates, points have `w = 1` and displacements have `w = 0`.

```rust
use ascirox::math::{Direction3, Point3, Vec4};

let start = Point3::new(2.0, 1.0, 0.0);
let end = Point3::new(7.0, 1.0, 0.0);
let offset: Direction3 = end - start;

assert_eq!(start + offset, end);
assert_eq!(Vec4::point(start), Vec4::new(2.0, 1.0, 0.0, 1.0));
assert_eq!(Vec4::direction(offset), Vec4::new(5.0, 0.0, 0.0, 0.0));
```

`Vec4::new` accepts arbitrary components. Use `ClipPosition` to identify
projected vertices and retain their original `w` until clipping is complete.

## Compute a triangle normal

The edge order determines which way the normal points. Parallel or zero-length
edges have no unique normal, so `Normal3::try_from_edges` returns `None`.

```rust
use ascirox::math::{Normal3, Point3, Vec3};

let a = Point3::new(1.0, 1.0, 0.0);
let b = Point3::new(4.0, 1.0, 0.0);
let c = Point3::new(1.0, 3.0, 0.0);

let normal = Normal3::try_from_edges(b - a, c - a).unwrap();
assert_eq!(normal.to_vec3(), Vec3::Z);
```

## Development

Use stable Rust with Cargo, rustfmt and Clippy. Run these checks from the
repository root on Windows or Linux.

```powershell
cargo +stable fmt --all -- --check
cargo +stable build --locked
cargo +stable clippy --locked --all-targets -- -D warnings
cargo +stable test --locked
```
