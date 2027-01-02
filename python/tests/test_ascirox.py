"""Exercise the installed wheel without importing the source directory."""

import math
import subprocess
import sys
import unittest
from importlib.metadata import distribution

import ascirox as ax


class PackageTests(unittest.TestCase):
    def test_metadata_and_resources(self):
        package = distribution("ascirox")
        self.assertEqual(ax.__version__, package.version)
        files = {str(path) for path in package.files}
        self.assertIn("ascirox/_native.pyi", files)
        self.assertIn("ascirox/py.typed", files)
        self.assertTrue(
            any(name.endswith(".dist-info/licenses/LICENSE") for name in files)
        )

    def test_terminal_fit(self):
        self.assertEqual(ax.available_frame_size((81, 25), 1), (80, 24))
        self.assertIsNone(ax.available_frame_size((1, 24)))
        self.assertIsNone(ax.available_frame_size((80, 1), 1))

    def test_redirected_stdout_is_not_a_terminal(self):
        script = """
import ascirox
try:
    ascirox.terminal_size()
except OSError:
    pass
else:
    raise AssertionError("a pipe has no terminal size")
"""
        subprocess.run(
            [sys.executable, "-I", "-c", script], stdout=subprocess.PIPE, check=True
        )


class RenderTests(unittest.TestCase):
    vertices = ((-1, -1, 0), (1, -1, 0), (0, 1, 0))

    def setUp(self):
        self.mesh = ax.Mesh(self.vertices, [(0, 1, 2)])
        self.renderer = ax.Renderer(16, 8)

    def test_solid_frame_includes_margins_and_final_newline(self):
        frame = self.renderer.render(self.mesh, position=(0, 0, -2), glyph="+")
        rows = ["", "", "", "++", "++++", "++++++", "", ""]
        self.assertEqual(frame, "".join(row.center(16) + "\n" for row in rows))

    def test_wireframe_and_clipping(self):
        frame = self.renderer.render(self.mesh, wireframe=True, glyph="*")
        self.assertIn("*", frame)
        self.assertNotIn("#", frame)
        clipped = self.renderer.render(self.mesh, position=(0, 0, 1))
        self.assertEqual(clipped, (" " * 16 + "\n") * 8)

    def test_shading_respects_orientation(self):
        light = ax.DirectionalLight((0, 0, 1), ambient=0, ramp=".@")
        front = self.renderer.render(self.mesh, light=light)
        back = self.renderer.render(self.mesh, rotation=(0, math.pi, 0), light=light)
        self.assertIn("@", front)
        self.assertIn(".", back)
        self.assertNotIn("@", back)

    def test_resize_and_recovery(self):
        self.renderer.resize(30, 12)
        with self.assertRaises(ValueError):
            self.renderer.resize(0, 12)
        with self.assertRaises(OverflowError):
            self.renderer.resize(sys.maxsize, 12)
        fresh = ax.Renderer(30, 12)
        self.assertEqual(self.renderer.render(self.mesh), fresh.render(self.mesh))

    def test_projection_is_checked_before_changing_the_grid(self):
        # The aspect fits in f32, but its reciprocal exceeds the camera's range.
        with self.assertRaises(ValueError):
            ax.Renderer(1, 1, cell_aspect=1e-39)
        renderer = ax.Renderer(8, 1, cell_aspect=1e-39)
        with self.assertRaises(ValueError):
            renderer.resize(1, 1)
        self.assertEqual(renderer.render(ax.Mesh([], [])), " " * 8 + "\n")

    def test_custom_cell_aspect_survives_resize(self):
        renderer = ax.Renderer(4, 4, cell_aspect=1)
        renderer.resize(16, 8)
        expected = ax.Renderer(16, 8, cell_aspect=1).render(self.mesh)
        self.assertEqual(renderer.render(self.mesh), expected)
        self.assertNotEqual(expected, self.renderer.render(self.mesh))

    def test_reject_invalid_geometry(self):
        with self.assertRaises(OverflowError):
            ax.Mesh(self.vertices, [(-1, 1, 2)])
        for face in [(0, 0, 1), (0, 1, 3)]:
            with self.subTest(face=face), self.assertRaises(ValueError):
                ax.Mesh(self.vertices, [face])
        with self.assertRaises(ValueError):
            ax.Mesh([(0, 0, math.nan)], [])
        with self.assertRaises(ValueError):
            ax.Mesh([(0, 0, 0), (1, 0, 0), (2, 0, 0)], [(0, 1, 2)])

    def test_reject_invalid_options(self):
        with self.assertRaises(ValueError):
            ax.Renderer(20, 10, cell_aspect=0)
        with self.assertRaises(ValueError):
            ax.DirectionalLight((0, 0, 0))
        with self.assertRaises(ValueError):
            ax.DirectionalLight((0, 0, 1), ramp="")
        light = ax.DirectionalLight((0, 0, 1))
        for options in [
            {"glyph": "\n"},
            {"glyph": "é"},
            {"light": light, "wireframe": True},
            {"light": light, "glyph": "#"},
            {"rotation": (math.inf, 0, 0)},
            {"position": (0, 0, math.nan)},
        ]:
            with self.subTest(options=options), self.assertRaises(ValueError):
                self.renderer.render(self.mesh, **options)
        self.assertIn("#", self.renderer.render(self.mesh))
