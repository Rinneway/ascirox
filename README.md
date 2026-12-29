# Ascirox

Ascirox is a Rust library for rendering 3D meshes into ASCII cells on the CPU.
Version 0.2.0 clips triangles and edges to the camera's view, draws wireframes
or filled surfaces and tests depth across all objects in a frame.

The library has no external dependencies. It stores coordinates as `f32`
and uses `f64` for intermediate calculations such as dot products and
surface normals.

## Add Ascirox to a Rust project

Run this command in your application's directory in Bash or PowerShell.

```sh
cargo add ascirox
```

Import the types you need from `ascirox::camera`, `ascirox::math`,
`ascirox::mesh` and `ascirox::renderer`. The [frame example](#render-a-frame)
below shows how to draw a mesh in your own application. To run the bundled
examples, use a checkout of the [Ascirox repository](https://github.com/Rinneway/ascirox).

## Watch the rotation demo

Run this command from the repository root in Bash or PowerShell. Use an
ANSI terminal with at least 80 columns and 24 rows and a monospaced font.

```sh
cargo +stable run --release --locked --example rotation
```

A cube, a torus and a trefoil knot rotate in turn for six seconds each.
The sequence repeats until you press Ctrl+C. Redirecting output to a file
or pipe produces one still per model, without terminal escape sequences.

The example builds the meshes once and computes each rotation from elapsed
time. It selects a glyph for each face from the angle between its normal
and a fixed light direction. Timing, shading and terminal output all live
in the example. The library returns a grid of cells.

## Render a frame

From the repository root, run the three-cube example in Bash or PowerShell.
It draws one square mesh with different transforms and glyphs, then prints
a single 76 by 24 frame. Use a monospaced terminal at least 76 columns wide.

```sh
cargo +stable run --locked --example scene
```

Create a renderer once. Start each frame with a camera and a background.
Every mesh drawn during that pass shares the same camera and depth buffer.

```rust
use ascirox::camera::{Camera, Perspective};
use ascirox::math::{Direction, Point, Point3, Transform, UnitQuat};
use ascirox::mesh::{Mesh, Triangle};
use ascirox::renderer::{Glyph, RenderMode, Renderer, Viewport};
use std::f32::consts::FRAC_PI_2;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let grid = Viewport::new(32, 12)?;
    let lens = Perspective::new(FRAC_PI_2, grid.aspect_ratio(), 0.1, 50.0)?;
    let camera = Camera::from_pose(Point::new(0.0, 0.0, 0.0), UnitQuat::IDENTITY, lens)?;
    let mesh = Mesh::new(
        vec![
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(-1.0, -1.0, 0.0),
            Point3::new(1.0, -1.0, 0.0),
        ],
        vec![Triangle::new([0, 1, 2])?],
    )?;
    let near = Transform::translation(Direction::new(-0.5, 0.0, -2.0)).unwrap();
    let far = Transform::translation(Direction::new(0.5, 0.0, -3.0)).unwrap();
    let mut renderer = Renderer::new(grid)?;
    let mut pass = renderer.begin_frame(&camera, Glyph::SPACE);
    pass.draw_mesh(&mesh, &near, RenderMode::Solid, Glyph::new(b'#')?)?;
    pass.draw_mesh(&mesh, &far, RenderMode::Wireframe, Glyph::new(b'+')?)?;
    let frame = pass.finish()?;
    for row in frame.rows() {
        println!("{}", row.iter().map(|g| g.as_char()).collect::<String>());
    }
    Ok(())
}
```

`begin_frame` clears the cells and depth buffer and copies the camera
matrices. Each draw borrows its mesh and model transform.
The renderer reuses space for projected vertices across objects and frames.
`Wireframe` tests only the original edges against the depth buffer. The
empty interior of a wireframe does not hide geometry behind it.

`finish` consumes the pass. On success it returns a read-only `Frame`
borrowing the cells. Finish reading it before starting another pass or
resizing the renderer. If a draw fails, the remaining draws and `finish`
return the first `RenderError`. Start another frame to recover. Dropping
an unfinished pass discards its output.

`renderer.resize(new_grid)` preserves the old grid if allocation fails.
Rebuild the camera projection when the grid's physical aspect ratio changes.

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

## Matrices and coordinate spaces

`Mat4::from_cols` takes four `Vec4` columns from left to right. Matrices
multiply column vectors. In `translation * rotation * scale * point`, scale
acts first, then rotation, then translation. Positive X points right, positive
Y points up, and the camera looks along negative Z in a right-handed frame.

`Point3`, `Direction3` and `Normal3` are aliases for local-space geometry.
`Transform<From, To>` checks the order of coordinate spaces at compile time.
The caller supplies the space labels when importing a raw matrix.

```rust
use ascirox::math::{LocalSpace, Mat4, Point, Point3, Transform, Vec4, WorldSpace};

let mut columns = Mat4::IDENTITY.to_cols();
columns[3] = Vec4::new(5.0, 0.0, 0.0, 1.0);
let model = Transform::<LocalSpace, WorldSpace>::try_from_affine(
    Mat4::from_cols(columns),
).unwrap();

let local = Point3::new(2.0, 1.0, 0.0);
let world: Point<WorldSpace> = model * local;
assert_eq!(world, Point::new(7.0, 1.0, 0.0));
assert_eq!(model.try_inverse().unwrap() * world, local);
```

| Mapping | Input | Output |
| --- | --- | --- |
| Model | `LocalSpace` | `WorldSpace` |
| View | `WorldSpace` | `ViewSpace` |
| Projection | `ViewSpace` | `ClipSpace` |

Compose them as `projection * view * model`. The result maps a local point
to a `ClipPosition` without dividing by `w`. An affine matrix must have a
last row of `[0, 0, 0, 1]`. Projection matrices may change `w`.

`Mat4::transpose` exchanges rows and columns. `Mat4::determinant` rounds to
`f32`, so a tiny nonzero determinant can round to zero. Use `try_inverse`
directly. It returns `None` for non-finite inputs, numerically singular
matrices and inverses that overflow `f32`.

## Rotations and model transforms

`UnitQuat` stores a unit quaternion in `(x, y, z, w)` order. Constructors
take radians. `from_euler(x, y, z)` rotates around fixed axes X, then Y,
then Z, equivalent to `qz * qy * qx`. For an arbitrary axis, use
`try_from_axis_angle` with a finite, nonzero direction. Quaternions
`q` and `-q` describe the same rotation, so compare their effect on a
direction when checking orientation.

`Transform::from_trs` scales along the source axes, rotates about the origin
and translates in the destination space. It rounds the scaled rotation
coefficients once. Multiplying separately stored matrices can produce
slightly different results. Negative factors reflect axes. A zero factor
collapses an axis and makes the transform non-invertible.

```rust
use ascirox::math::{Direction, LocalSpace, Point3, Transform, UnitQuat, Vec3, WorldSpace};
use std::f32::consts::FRAC_PI_2;

let offset = Direction::<WorldSpace>::new(5.0, 0.0, 1.0);
let turn = UnitQuat::rotation_z(FRAC_PI_2).unwrap();
let scale = Vec3::new(2.0, 3.0, 1.0);
let model = Transform::<LocalSpace, WorldSpace>::from_trs(offset, turn, scale).unwrap();

let world = model * Point3::new(2.0, 1.0, 0.0);
assert!((world.to_vec3() - Vec3::new(2.0, 4.0, 1.0)).length() < 1e-6);
```

For a single operation, use `translation`, `rotation`, `scale` or
`uniform_scale`. Constructors taking raw angles, offsets or scale factors
return `None` on non-finite input. `rotation` takes a validated `UnitQuat`
and returns the transform directly.

## Project a world point

`Camera<P>` combines a world-to-view transform with a projection model.
`Perspective::new` takes a vertical field of view in radians, the physical
width-to-height ratio, and positive near and far distances in that order.
The near distance must be smaller than the far distance.
If the depth range is so large that the `f32` matrix would lose its far
plane, construction returns `CameraError::UnrepresentableMatrix`. Move
the near plane farther from the eye or reduce the far distance.

```rust
use ascirox::camera::{Camera, CameraError, Perspective};
use ascirox::math::{Direction, Point, UnitQuat};
use std::f32::consts::FRAC_PI_2;

fn main() -> Result<(), CameraError> {
    let lens = Perspective::new(FRAC_PI_2, 1.0, 1.0, 11.0)?;
    let eye = Point::new(0.0, 0.0, 5.0);
    let target = Point::new(0.0, 0.0, 0.0);
    let up = Direction::new(0.0, 1.0, 0.0);
    let camera = Camera::look_at(eye, target, up, lens)?;

    let clip = camera.project(Point::new(1.0, 0.0, 0.0)).to_vec4();
    assert!((clip.x - 1.0).abs() < 1e-6);
    assert!((clip.z - 4.4).abs() < 1e-6);
    assert_eq!(clip.w, 5.0);

    let pose = Camera::from_pose(eye, UnitQuat::IDENTITY, lens)?;
    assert_eq!(camera.view(), pose.view());
    Ok(())
}
```

The orientation in `from_pose` rotates the camera axes into world space.
`look_at` uses the up direction to resolve roll. Both constructors return
a `CameraError` if the view or the combined transform cannot be built.

The renderer computes `camera.view() * model` once per object and projects
the camera-relative positions. This keeps small depth offsets intact when
the camera and object move together. The cached `camera.view_projection()`
rounds its coefficients to `f32` and can lose precision at clip boundaries.
Keep each `ClipPosition` intact for clipping. With perspective, `w = -z_view`,
the X and Y bounds are `[-w, w]`, and the depth bounds are `[0, w]`.
Points on or behind the eye plane retain their zero or negative `w`.

## Match the camera to a terminal grid

Use `Viewport` to match the camera's aspect ratio to the terminal grid.
An 8 by 16 pixel cell has a width-to-height ratio of 0.5, the default for
`Viewport::new`. Use `Viewport::with_cell_aspect` for other cell proportions.

```rust
use ascirox::camera::Perspective;
use ascirox::renderer::Viewport;
use std::f32::consts::FRAC_PI_2;

let viewport = Viewport::new(120, 40).unwrap();
assert_eq!(viewport.aspect_ratio(), 1.5);
let lens = Perspective::new(FRAC_PI_2, viewport.aspect_ratio(), 0.1, 100.0).unwrap();
```

The projection accounts for cell proportions once. A change to the grid
size or font metrics requires a new viewport and projection.

## Read an ASCII frame

A glyph holds one printable ASCII character, including space. A frame borrows
the cells in row-major order. The first row starts at the top left.

```rust
use ascirox::renderer::{Frame, Glyph};

fn rows_with_mark(frame: Frame<'_>, mark: Glyph) -> usize {
    frame.rows().filter(|row| row.contains(&mark)).count()
}

let mark = Glyph::try_from('#').unwrap();
assert_eq!(mark.as_byte(), b'#');
assert!(Glyph::new(b'\n').is_err());
```

Use `frame.get(x, y)` for a single cell or `frame.glyphs()` for the full
slice. Neither access allocates memory. Call `frame.glyphs().to_vec()` to
retain a snapshot across frames.

The internal framebuffer stores a depth for each cell. After clipping and
perspective division, depth ranges from 0 (near) to 1 (far). The closest
fragment wins. Equal depths keep the first glyph, and a space occludes
farther fragments just like any other glyph. Clearing resets every depth
to positive infinity so a fragment on the far plane can still be drawn.

The internal line rasterizer takes one clipped mesh edge at a time. It
keeps fractional screen coordinates until it selects a cell, interpolates
depth in screen space and samples both endpoints. Points on the right or
bottom boundary fall in the last column or row. Reversing an edge preserves
its coverage and depth.

The internal triangle rasterizer tests cell centers inside each triangle's
bounding box. On a shared edge, the top-left rule assigns each center to
one face. Barycentric weights interpolate the projected depth at that center.
Both windings are visible. A triangle with zero projected area covers no cells.

Run the previews from Bash or PowerShell. The wireframe test draws the
original edges. The fill tests show a triangle before and after clipping,
then two intersecting faces marked with `#` and `+`. Reversing the draw
order produces the same image for these faces.

```sh
cargo +stable test --locked --lib projected_wireframe -- --nocapture
cargo +stable test --locked --lib projected_fill -- --nocapture --test-threads=1
```

## Build an indexed mesh

`Mesh` owns local positions and triangles in separate buffers. Each
`Triangle` stores three distinct `u32` indices. The front face is the side
from which the corners appear counterclockwise. Use `reversed()` to flip it.

```rust
use ascirox::math::Point3;
use ascirox::mesh::{Mesh, MeshError, Triangle};

fn main() -> Result<(), MeshError> {
    let positions = vec![
        Point3::new(-1.0, -1.0, 0.0),
        Point3::new(1.0, -1.0, 0.0),
        Point3::new(1.0, 1.0, 0.0),
        Point3::new(-1.0, 1.0, 0.0),
    ];
    let triangles = vec![Triangle::new([0, 1, 2])?, Triangle::new([0, 2, 3])?];
    let mesh = Mesh::new(positions, triangles)?;

    let points = mesh.positions();
    assert_eq!(points.len(), 4);
    assert_eq!(mesh.triangles().len(), 2);
    assert_eq!(mesh.triangle_positions(1), Some([points[0], points[2], points[3]]));
    Ok(())
}
```

`Mesh::new` takes ownership of the vectors without copying their contents.
It rejects non-finite positions, indices outside the position buffer and
triangles with zero area. Empty meshes and unused finite positions are valid.

Borrow the buffers with `positions()` and `triangles()`. To project the mesh,
transform each position once and use the same indices to read the projected
corners. The two triangles above share positions 0 and 2.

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
repository root in Bash or PowerShell.

```sh
cargo +stable fmt --all -- --check
cargo +stable build --locked
cargo +stable clippy --locked --all-targets -- -D warnings
cargo +stable test --locked
cargo +stable test --release --locked
cargo +stable test --locked --example rotation
cargo +stable doc --no-deps --locked
```

## Publishing

For each release, update the package version in `Cargo.toml`, refresh
`Cargo.lock` and merge the changes into `main`. Publish a GitHub release
with a matching tag such as `v0.3.0`. For a version such as `0.3.0-rc.1`,
use `v0.3.0-rc.1` and mark the GitHub release as a prerelease.

The [publish workflow](https://github.com/Rinneway/ascirox/blob/main/.github/workflows/publish.yml)
tests the tagged commit and runs a Cargo dry run before uploading a new
version. It uses [Trusted Publishing](https://crates.io/docs/trusted-publishing)
with the GitHub environment `crates-io` and workflow filename `publish.yml`.
Publishing a draft triggers the workflow. Saving a draft or pushing a tag alone
does not.

## License and attribution

Ascirox uses the [zlib/libpng License with Acknowledgement](https://spdx.org/licenses/zlib-acknowledgement.html).
Commercial and closed-source products may use Ascirox. Include this credit
in the product documentation, for example in a credits file shipped with it.

> Portions Copyright (c) 2026 Rinneway (Ascirox engine)

Preserve the complete notice in source distributions, clearly identify
modified versions and credit the original authorship accurately. See
`LICENSE` for the full terms.
