# Ascirox

Ascirox is a Rust library for 3D graphics in the terminal. The current build
provides a three-component vector type with no external dependencies.

## Compute a triangle normal

The order of the edges determines which way the normal points.
If the vertices lie on a line or two vertices coincide, the triangle has
no unique normal and `try_normalize()` returns `None`.

```rust
use ascirox::math::Vec3;

let a = Vec3::new(1.0, 1.0, 0.0);
let b = Vec3::new(4.0, 1.0, 0.0);
let c = Vec3::new(1.0, 3.0, 0.0);

let normal = (b - a).cross(c - a).try_normalize();
assert_eq!(normal, Some(Vec3::Z));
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
