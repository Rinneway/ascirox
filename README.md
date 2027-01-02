<h1 align="center">
  <img src="https://raw.githubusercontent.com/Rinneway/ascirox/main/.github/assets/ascirox.png" width="100%" alt="ASCIRØX — Reality. Rendered in characters.">
</h1>

<p align="center">
  <a href="https://crates.io/crates/ascirox"><img alt="Ascirox on crates.io" src="https://img.shields.io/crates/v/ascirox?style=flat-square&amp;labelColor=252b29&amp;color=aaff75"></a>
  <a href="https://docs.rs/ascirox/latest/ascirox/"><img alt="API documentation on docs.rs" src="https://img.shields.io/docsrs/ascirox?style=flat-square&amp;label=docs.rs&amp;labelColor=252b29&amp;color=aaff75"></a>
  <a href="https://github.com/Rinneway/ascirox/actions/workflows/ci.yml"><img alt="Rust CI on main" src="https://img.shields.io/github/actions/workflow/status/Rinneway/ascirox/ci.yml?branch=main&amp;style=flat-square&amp;label=CI&amp;labelColor=252b29"></a>
</p>

<p align="center">
  <strong>Ascirox renders 3D meshes into ASCII characters.</strong><br>
  A CPU renderer written in Rust.
</p>

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="https://raw.githubusercontent.com/Rinneway/ascirox/main/.github/assets/rotation.png">
  <img src="https://raw.githubusercontent.com/Rinneway/ascirox/main/.github/assets/rotation.gif" width="100%" alt="A cube, a torus and a trefoil knot rotating side by side, shaded with ASCII characters">
</picture>

Mix wireframes and filled triangles in the same frame. Ascirox clips them
to the camera's view and keeps the nearest glyph in each cell. The
`0.3.0-alpha.1` preview adds flat shading with a directional light and a
customizable sequence of ASCII characters.

## Quick start

To use the renderer from Python, see the
[Python installation guide and example](https://github.com/Rinneway/ascirox/tree/main/python).
The first planned PyPI release is `0.3.0a2`.

For the stable release, run this in your Rust project's directory using
Bash or PowerShell.

```sh
cargo add ascirox
```

To try [flat shading](https://docs.rs/ascirox/0.3.0-alpha.1/ascirox/renderer/struct.RenderPass.html#method.draw_lit_mesh),
pin the alpha explicitly. Its API may change before `0.3.0`.

```sh
cargo add "ascirox@=0.3.0-alpha.1"
```

To try the [rotation demo](https://github.com/Rinneway/ascirox/tree/main/examples/rotation)
with stable Rust, clone the repository using the GitHub CLI.

```sh
gh repo clone Rinneway/ascirox
cd ascirox
cargo run --release --example rotation
```

When building this checkout, Cargo automatically includes `windows-sys` on
Windows and `libc` on Linux. These bindings are required on their respective
targets, even with `--no-default-features`. No separate installation is needed.

Use a monospaced font in an ANSI terminal. Each frame occupies 100 columns
and 40 rows, plus a caption. Allow at least 101 columns and 42 rows to
avoid wrapping or scrolling. Each model runs for six seconds. Press
`Ctrl+C` to stop.

<details>
<summary>Animation and still frames</summary>

The terminal demo cycles through the cube, torus and trefoil knot shown
above, then a **tesseract** (a four-dimensional hypercube). The tesseract
appears 18 seconds into the 24-second loop.

The first three meshes are built once. The [tesseract](https://github.com/Rinneway/ascirox/blob/main/examples/rotation/tesseract.rs)
rotates its 16 corners in the XW plane and projects them into 3D. The
fourth coordinate controls perspective. The two layers at `w = ±1` start
as nested cubes. Each frame, the demo connects the projected corners
with 32 thin rods so the inner edges remain visible.

The renderer projects each shared vertex once per draw. A fixed light
and a ramp of ASCII characters give each triangle its shade. The example
calls `draw_lit_mesh` once per frame, writes the frame into a reusable byte
buffer with `write_frame`, then appends the model name.

Redirect the demo to a file or pipe to get one still per model without
terminal escape sequences. For a single scene, run the
[three-cube example](https://github.com/Rinneway/ascirox/blob/main/examples/scene.rs)
from the repository root. It draws a square mesh with different transforms
and glyphs, then prints a 76 × 24 frame.

```sh
cargo +stable run --locked --example scene
```

</details>

## Render a frame

Draw the same triangle twice. The closer copy uses a solid `#` fill.
It hides part of the farther copy's `+` outline, even though the outline
is drawn last.

```text
     #
    ###  +
   #####+ +
  ######+  ++
 ########+++++
##########
```

<details>
<summary>Run the complete Rust example in <code>src/main.rs</code></summary>

After `cargo add ascirox`, paste the following into `src/main.rs` and run
`cargo run` from your application directory. The output above omits the
empty margins.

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

</details>

## API guide

| Module | What it does |
| --- | --- |
| [`math`](https://docs.rs/ascirox/0.3.0-alpha.1/ascirox/math/) | Work with points, directions, matrices, quaternions and typed transforms. |
| [`mesh`](https://docs.rs/ascirox/0.3.0-alpha.1/ascirox/mesh/) | Build indexed triangles and validate geometry. |
| [`camera`](https://docs.rs/ascirox/0.3.0-alpha.1/ascirox/camera/) | Position the camera and project world coordinates into clip space. |
| [`lighting`](https://docs.rs/ascirox/0.3.0-alpha.1/ascirox/lighting/) | Compute surface brightness from a directional light and an ambient floor. |
| [`renderer`](https://docs.rs/ascirox/0.3.0-alpha.1/ascirox/renderer/) | Draw meshes, map brightness to glyphs, test depth and read the finished frame. |
| [`output`](https://github.com/Rinneway/ascirox/tree/main/src/output) | Fit frames to the terminal, write plain ASCII or display frames in an ANSI session (repository checkout only). |
| [`input`](https://github.com/Rinneway/ascirox/tree/main/src/input) | Poll printable ASCII, arrows, Escape and Ctrl+C on Windows and Linux (repository checkout only). |

Coordinates use `f32`. The library uses `f64` for intermediate calculations
such as dot products, surface normals and screen-space edge tests.

<details>
<summary>Shade a mesh with a directional light (0.3.0-alpha.1)</summary>

To shade the near triangle in the frame example, add these lines before
`begin_frame`. Reuse the light and ramp across frames.

```rust
use ascirox::lighting::DirectionalLight;
use ascirox::renderer::GlyphRamp;

let direction = ascirox::math::Direction::new(-0.48, 0.6, 0.64);
let light = DirectionalLight::new(direction, 0.2).unwrap();
let ramp = GlyphRamp::new(".:-=+*#@").unwrap();
```

Replace the first `pass.draw_mesh(...)` call with
`pass.draw_lit_mesh(&mesh, &near, &light, &ramp)?;`. The wireframe and
the shaded triangle still share one depth buffer.

The light direction points from the surface toward the source in world
space. A triangle facing away receives only the ambient brightness
(`0.2` here). Reversing its winding flips its normal. The renderer selects
one glyph per triangle, even when clipping splits it into several pieces.

Order the ramp from darkest to brightest for your terminal. A space still
hides geometry behind it. The [rotation demo](https://github.com/Rinneway/ascirox/blob/main/examples/rotation/main.rs)
uses `GlyphRamp::default()` and zero ambient light.

</details>

<details>
<summary>Size a frame to fit the terminal (repository checkout only)</summary>

`terminal_size()` reads the visible columns and rows of standard output on
Windows and Linux. For files and pipes, choose a fixed grid and use
`write_frame`. For an ANSI session on standard output, check the size
before starting each frame.

`available_frame_size(size, 1)` leaves the rightmost column unused to
avoid wrapping and reserves one row for a caption. A 121 × 41 terminal
then fits a 120 × 40 frame. Pass `0` for a frame without a caption.
Each dimension is capped at 32,767 cells.

```rust
use ascirox::camera::{Camera, Perspective};
use ascirox::output::{Terminal, available_frame_size, terminal_size};
use ascirox::renderer::{Renderer, Viewport};
use std::error::Error;
use std::f32::consts::FRAC_PI_4;
use std::io::{ErrorKind, Write};

fn prepare_frame(
    terminal: &mut Terminal<impl Write>,
    renderer: &mut Renderer,
    camera: &mut Camera<Perspective>,
) -> Result<bool, Box<dyn Error>> {
    let area = match terminal_size() {
        Ok(size) => available_frame_size(size, 1),
        // A terminal can temporarily report an empty grid during a resize.
        Err(e) if e.kind() == ErrorKind::InvalidData => None,
        Err(e) => return Err(e.into()),
    };
    let Some((width, height)) = area else {
        terminal.invalidate();
        return Ok(false);
    };

    let current = renderer.viewport();
    if (width, height) != (current.width(), current.height()) {
        let grid = Viewport::with_cell_aspect(width, height, current.cell_aspect())?;
        // Reuse the application's vertical field of view and clipping distances.
        let lens = Perspective::new(FRAC_PI_4, grid.aspect_ratio(), 0.1, 50.0)?;
        let updated = camera.with_lens(lens)?;
        renderer.resize(grid)?;
        *camera = updated;
    }
    Ok(true)
}
```

Use the same lens parameters as the initial camera. When `prepare_frame`
returns `false`, skip drawing and wait for the next tick. Calling
`invalidate()` schedules a single clear before the next valid frame,
even if the terminal returns to its original size.

</details>

<details>
<summary>Write a frame as plain ASCII (repository checkout only)</summary>

Use `write_frame` with any `std::io::Write` destination. It preserves spaces,
ends every row with one LF (`\n`) and adds no ANSI escape sequences.

```rust
use ascirox::output::write_frame;
use ascirox::renderer::Frame;
use std::io::{self, Write};

fn print_frame(frame: Frame<'_>) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    write_frame(&mut stdout, frame)?;
    stdout.flush()
}
```

Pass `&mut Vec<u8>` to append a frame in memory. Call `clear()` on the vector
before the next frame to reuse its capacity. The caller decides when to flush
a buffered destination, for example after adding a caption.

</details>

<details>
<summary>Position a frame in an ANSI terminal (repository checkout only)</summary>

`CellPosition::new(x, y)` sets the top-left cell of a frame. Both coordinates
start at zero. The example below leaves four columns on the left and two
rows above the image.

```rust
use ascirox::output::{CellPosition, write_ansi_frame};
use ascirox::renderer::Frame;
use std::io::{self, Write};

fn draw_panel(output: &mut impl Write, frame: Frame<'_>) -> io::Result<()> {
    write_ansi_frame(output, frame, CellPosition::new(4, 2))?;
    output.flush()
}
```

`write_ansi_frame` positions the cursor before each row, preserves spaces
and adds no line breaks. It checks that every cell fits within one-based
ANSI coordinates 1 through 32,767 before writing. The caller checks the
actual terminal size and leaves a spare column if the terminal wraps at
the right edge. Use `write_frame` for plain files and pipes.

</details>

<details>
<summary>Display frames on the alternate screen (repository checkout only)</summary>

Open one `Terminal` per animation. It switches to the alternate screen,
hides the cursor and clears the display. The first `present` writes the full
frame at the top left. Later calls update changed spans, including spaces
that erase old glyphs. Nearby changes share a cursor command when rewriting
the gap costs no more bytes than moving the cursor.

The session keeps a copy of the last successfully flushed frame. An identical
frame skips both writing and flushing. A change in frame dimensions, an
explicit `invalidate()` or a failed write or flush forces a clear and a full
redraw on the next valid frame. Keep the session open between frames and
give it exclusive access to the display.

```rust
use ascirox::output::{Terminal, available_frame_size, terminal_size, write_frame};
use ascirox::renderer::Frame;
use std::io::{self, IsTerminal, Write};
use std::time::Duration;

fn preview(frame: Frame<'_>) -> io::Result<()> {
    let mut output = io::stdout().lock();
    if !output.is_terminal() {
        write_frame(&mut output, frame)?;
        return output.flush();
    }

    let area = available_frame_size(terminal_size()?, 0);
    if area.is_none_or(|(width, height)| frame.width() > width || frame.height() > height) {
        return Err(io::Error::other("frame needs more room in this terminal"));
    }

    let mut terminal = Terminal::enter(output)?;
    terminal.present(frame)?;
    std::thread::sleep(Duration::from_secs(2));
    terminal.finish()
}
```

Use an ANSI-capable terminal with the main screen active and a visible
cursor. Check that the frame fits when the window changes. `finish()`
shows the cursor, returns to the main screen and reports cleanup errors.
If the session goes out of scope early, `Drop` attempts the same cleanup.
The session leaves input modes alone. An unhandled Ctrl+C or other abrupt
termination can skip cleanup, so arrange an orderly exit in your application.

</details>

<details>
<summary>Poll terminal keys on Windows and Linux (repository checkout only)</summary>

`TerminalInput::enter()` disables line editing and echo while preserving
the terminal's Ctrl+C policy. Use `enter_interactive()` when your loop
handles Ctrl+C and needs time to restore the screen before exiting.
Both modes leave output settings alone. Give the session exclusive access
to the input queue and mode until it ends.

```rust
use ascirox::input::{KeyCode, TerminalInput};
use std::io;
use std::time::Duration;

fn run(mut draw: impl FnMut(f32) -> io::Result<()>) -> io::Result<()> {
    let mut input = TerminalInput::enter_interactive()?;
    let mut yaw = 0.0;
    'frames: loop {
        for _ in 0..32 {
            let Some(event) = input.poll_event()? else { break };
            let step = 5.0_f32.to_radians() * f32::from(event.repeat_count.get());
            match event.code {
                KeyCode::Left | KeyCode::Char('a' | 'A') => yaw -= step,
                KeyCode::Right | KeyCode::Char('d' | 'D') => yaw += step,
                KeyCode::Escape | KeyCode::CtrlC => break 'frames,
                _ => {}
            }
        }
        draw(yaw)?;
        std::thread::sleep(Duration::from_millis(16));
    }
    input.finish()
}
```

`poll_event()` returns `Ok(None)` when no complete key is ready within
the current poll. Unsupported keys and releases are ignored. Windows can
group several repeats into one event. Linux reports each press separately
and recognizes both CSI and SS3 arrow sequences. A lone Escape on Linux
requires a later poll at least 30 ms after the first byte. Poll regularly
to distinguish it from a sequence prefix. Alt combinations, Unicode text
input and held-key state are outside this interface.

Redirected input returns an I/O error. A second active session returns
`AlreadyExists`. Call `finish()` to check restoration errors. Dropping the
session also attempts restoration. Neither mode installs signal handlers.
External signals and forced exits can still bypass cleanup.

</details>

<details>
<summary>Share a depth buffer across draws and handle errors</summary>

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

</details>

<details>
<summary>Build an indexed mesh</summary>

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

</details>

<details>
<summary>Match the camera to a terminal grid</summary>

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

The projection accounts for cell proportions once. When the grid or font
metrics change, create a new viewport and update the lens if the aspect
ratio changes.

In a repository checkout, `camera.with_lens(new_lens)?` returns a new
camera with the same position and orientation. Prepare it before calling
`renderer.resize(new_viewport)?` and replace the old camera only after
the resize succeeds.

</details>

<details>
<summary>Read a frame and understand depth testing</summary>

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

</details>

<details>
<summary>Project a world point with a perspective camera</summary>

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

</details>

<details>
<summary>Distinguish points from directions</summary>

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

</details>

<details>
<summary>Compose matrices across coordinate spaces</summary>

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

</details>

<details>
<summary>Rotate and scale a model</summary>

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

</details>

<details>
<summary>Compute a triangle normal</summary>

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

</details>

## Development

<details>
<summary>Build and test the Python package</summary>

Use stable Rust and a virtual environment with CPython 3.11 or newer.
From the repository root, run these commands in Bash or PowerShell.

```sh
python -m pip install .
python -I -m unittest discover -s python/tests
cargo +stable clippy --locked --package ascirox-py --all-targets -- -D warnings
```

The `ascirox-py` workspace member links the local Rust crate through PyO3.
The default Cargo build still targets the Rust library alone.

</details>

<details>
<summary>Build, test and check the documentation</summary>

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

</details>

<details>
<summary>Publish a release</summary>

For each release, update the shared `[workspace.package]` version in
`Cargo.toml`, run `cargo +stable check --workspace` with Python available
to refresh `Cargo.lock`, and merge the changes into `main`. Publish a GitHub release
with a matching tag such as `v0.3.0`. For a version such as `0.3.0-rc.1`,
use `v0.3.0-rc.1` and mark the GitHub release as a prerelease.

The [publish workflow](https://github.com/Rinneway/ascirox/blob/main/.github/workflows/publish.yml)
tests the tagged commit and runs a Cargo dry run before uploading a new
version. It uses [Trusted Publishing](https://crates.io/docs/trusted-publishing)
with the GitHub environment `crates-io` and workflow filename `publish.yml`.
Publishing a draft triggers the workflow. Saving a draft or pushing a tag alone
does not.

Starting with `v0.3.0-alpha.2`, the same workflow also publishes
`ascirox` on PyPI. Maturin translates the shared version to Python notation,
so the first Python release is `0.3.0a2`. The
[Python workflow](https://github.com/Rinneway/ascirox/blob/main/.github/workflows/python.yml)
builds a Windows wheel and builds the Linux wheel from the source archive.
Both wheels must pass tests on CPython 3.11 and 3.14 before publication.
The workflow publishes to crates.io first. If a PyPI upload fails, rerun the
workflow for the same release. It skips an existing crate version and already
uploaded Python files. Only the PyPI job in `publish.yml` requests PyPI credentials.

Before the first release, add a
[pending GitHub publisher](https://docs.pypi.org/trusted-publishers/creating-a-project-through-oidc/)
for project `ascirox`, owner `Rinneway`, repository `ascirox`, workflow
`publish.yml` and environment `pypi`. Restrict this environment to tags
matching `v*`. No PyPI API token is required.

</details>

## License and attribution

Ascirox uses the [zlib/libpng License with Acknowledgement](https://spdx.org/licenses/zlib-acknowledgement.html).
Commercial and closed-source products may use Ascirox. Include this credit
in the product documentation, for example in a credits file shipped with it.

> Portions Copyright (c) 2026 Rinneway (Ascirox engine)

Preserve the complete notice in source distributions, clearly identify
modified versions and credit the original authorship accurately. See
[LICENSE](https://github.com/Rinneway/ascirox/blob/main/LICENSE) for the full terms.
