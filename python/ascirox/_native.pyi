from collections.abc import Sequence
from typing import TypeAlias

_Vector: TypeAlias = tuple[float, float, float]
_Size: TypeAlias = tuple[int, int]

class Mesh:
    def __init__(
        self,
        vertices: Sequence[_Vector],
        triangles: Sequence[tuple[int, int, int]],
    ) -> None: ...

class DirectionalLight:
    def __init__(
        self,
        direction: _Vector,
        *,
        ambient: float = 0.2,
        ramp: str | None = None,
    ) -> None: ...

class Renderer:
    def __init__(
        self, width: int, height: int, *, cell_aspect: float = 0.5
    ) -> None: ...
    def resize(self, width: int, height: int) -> None: ...
    def render(
        self,
        mesh: Mesh,
        *,
        position: _Vector = (0.0, 0.0, -3.0),
        rotation: _Vector = (0.0, 0.0, 0.0),
        glyph: str | None = None,
        wireframe: bool = False,
        light: DirectionalLight | None = None,
    ) -> str: ...

def terminal_size() -> _Size: ...
def available_frame_size(size: _Size, reserved_rows: int = 0) -> _Size | None: ...
