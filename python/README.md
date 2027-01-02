# Ascirox for Python

Ascirox renders indexed 3D meshes into ASCII text. The Rust extension handles
projection, clipping, depth testing and shading. Python receives a string
that you can print, save or display in a terminal.

## Installation

Use CPython 3.11 or newer. The first planned Python release is
`0.3.0a2`, built from the Rust tag `v0.3.0-alpha.2`. Once published,
install that preview from PyPI in Bash or PowerShell.

```sh
python -m pip install "ascirox==0.3.0a2"
```

The wheels target standard CPython builds on x86-64 Windows and x86-64
Linux with glibc 2.28 or newer. Each platform uses one CPython 3.11+
stable ABI wheel. Installing a matching wheel requires no Rust toolchain.

To build from a checkout, install stable Rust and a native linker. Run
the following from the repository root in Bash or PowerShell.

```sh
python -m pip install .
```

## Render a triangle

```python
from ascirox import DirectionalLight, Mesh, Renderer

mesh = Mesh(
    vertices=[(-1, -1, 0), (1, -1, 0), (0, 1, 0)],
    triangles=[(0, 1, 2)],
)
renderer = Renderer(40, 16)
light = DirectionalLight((0, 0, 1), ramp=" .:+#")
print(renderer.render(mesh, light=light), end="")
```

Each call returns a complete frame with a newline after every row.
The renderer preserves trailing spaces and writes no terminal control
sequences. Reuse the same mesh and renderer across frames.

## Python API

- `Mesh(vertices, triangles)` accepts XYZ triples and zero-based index
  triples. Each triangle must have three distinct, non-collinear points.
- `Renderer(width, height, cell_aspect=0.5)` allocates a grid. Cell aspect
  is the width of one character divided by its height. Use
  `renderer.resize(width, height)` to update the grid and camera projection
  together. If resizing fails, the previous grid and projection remain usable.
- `renderer.render(mesh)` draws one solid mesh using `#`. The camera sits at
  the origin, looks down negative Z and has a 90-degree vertical field of
  view. The near and far planes are at distances 0.1 and 100. The default
  mesh position is `(0, 0, -3)`. Pass `position=(x, y, z)` and
  `rotation=(rx, ry, rz)` to apply XYZ rotations in radians before translation.
- Use `glyph="+"` for a different printable ASCII character or
  `wireframe=True` to draw edges. For shading, pass `light` alone without
  `glyph` or `wireframe=True`. A `DirectionalLight` points toward the light
  source. Its ambient brightness defaults to 0.2 and its ramp runs from
  dark to bright.
- `ascirox.terminal_size()` reads the terminal attached to standard output
  on Windows and Linux. It raises `OSError` for redirected output.
  `ascirox.available_frame_size((columns, rows), reserved_rows=0)` leaves
  the rightmost column free and returns `None` when no cell fits.

Invalid geometry, camera parameters or rendering options raise `ValueError`.
Indices outside the unsigned 32-bit range and unrepresentable buffer sizes
raise `OverflowError`. A failed render buffer allocation raises `MemoryError`.

## License

The [license](https://github.com/Rinneway/ascirox/blob/main/LICENSE)
requires the following credit in the documentation of products using Ascirox.

> Portions Copyright (c) 2026 Rinneway (Ascirox engine)
