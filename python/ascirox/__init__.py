"""Render indexed 3D meshes into plain ASCII frames."""

from importlib.metadata import version

from ._native import (
    DirectionalLight,
    Mesh,
    Renderer,
    available_frame_size,
    terminal_size,
)

__version__ = version("ascirox")
__all__ = [
    "DirectionalLight",
    "Mesh",
    "Renderer",
    "__version__",
    "available_frame_size",
    "terminal_size",
]
