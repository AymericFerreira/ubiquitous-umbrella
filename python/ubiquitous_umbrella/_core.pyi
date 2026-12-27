from collections.abc import Iterable, Sequence
from os import PathLike
from typing import Any

import numpy as np
from numpy.typing import ArrayLike, NDArray

class _Shape:
    def sample_interior(self, n: int, seed: int | None = None) -> NDArray[np.float64]: ...
    def sample_surface(self, n: int, seed: int | None = None) -> NDArray[np.float64]: ...
    def contains(self, points: ArrayLike) -> NDArray[np.bool_]: ...
    def bounds(self) -> NDArray[np.float64]: ...
    def interior_size(self) -> float | None: ...
    def interior_size_bounds(self) -> tuple[float, float]: ...
    def surface_size(self) -> float | None: ...
    def _check(
        self, points: ArrayLike, surface: bool
    ) -> tuple[
        str, float, float, float, tuple[list[float], float], tuple[list[float], float]
    ]: ...

class _Shape2D(_Shape):
    def __or__(self, other: _Shape2D) -> Combined2D: ...
    def __and__(self, other: _Shape2D) -> Combined2D: ...
    def __sub__(self, other: _Shape2D) -> Combined2D: ...

class _Shape3D(_Shape):
    def __or__(self, other: _Shape3D) -> Combined3D: ...
    def __and__(self, other: _Shape3D) -> Combined3D: ...
    def __sub__(self, other: _Shape3D) -> Combined3D: ...

# Only the operators above make these.
class Combined2D(_Shape2D): ...
class Combined3D(_Shape3D): ...

class Disk(_Shape2D):
    def __init__(self, radius: float = 1.0, center: Sequence[float] = (0.0, 0.0)) -> None: ...

class Rectangle(_Shape2D):
    def __init__(
        self, size: Sequence[float] = (1.0, 1.0), center: Sequence[float] = (0.0, 0.0)
    ) -> None: ...

class Sphere(_Shape3D):
    def __init__(self, radius: float = 1.0, center: Sequence[float] = (0.0, 0.0, 0.0)) -> None: ...

class Cuboid(_Shape3D):
    def __init__(
        self, size: Sequence[float] = (1.0, 1.0, 1.0), center: Sequence[float] = (0.0, 0.0, 0.0)
    ) -> None: ...

class Triangle(_Shape2D):
    def __init__(self, a: Sequence[float], b: Sequence[float], c: Sequence[float]) -> None: ...

class Cylinder(_Shape3D):
    def __init__(
        self,
        radius: float = 1.0,
        height: float = 1.0,
        center: Sequence[float] = (0.0, 0.0, 0.0),
    ) -> None: ...

class Tetrahedron(_Shape3D):
    def __init__(
        self, a: Sequence[float], b: Sequence[float], c: Sequence[float], d: Sequence[float]
    ) -> None: ...

class Polygon(_Shape2D):
    def __init__(self, vertices: ArrayLike, holes: Iterable[ArrayLike] | None = None) -> None: ...

class Mesh(_Shape3D):
    def __init__(
        self,
        vertices: ArrayLike,
        faces: Iterable[Iterable[int]] | NDArray[np.integer],
        *,
        join_corners: float | None = None,
        close_holes: bool = False,
        fill_overlaps: bool = False,
    ) -> None: ...
    @staticmethod
    def convex_hull(points: ArrayLike) -> Mesh: ...

class Ellipsoid(_Shape3D):
    def __init__(
        self, radii: Sequence[float] = (1.0, 1.0, 1.0), center: Sequence[float] = (0.0, 0.0, 0.0)
    ) -> None: ...

class Torus(_Shape3D):
    def __init__(
        self,
        major_radius: float = 1.0,
        minor_radius: float = 0.5,
        center: Sequence[float] = (0.0, 0.0, 0.0),
    ) -> None: ...

class Cone(_Shape3D):
    def __init__(
        self,
        radius: float = 1.0,
        height: float = 1.0,
        center: Sequence[float] = (0.0, 0.0, 0.0),
    ) -> None: ...

class Capsule(_Shape3D):
    def __init__(
        self,
        radius: float = 1.0,
        height: float = 1.0,
        center: Sequence[float] = (0.0, 0.0, 0.0),
    ) -> None: ...

class Triangle3D(_Shape3D):
    def __init__(self, a: Sequence[float], b: Sequence[float], c: Sequence[float]) -> None: ...

# It is in 2D or in 3D, and only the lengths of low and high tell which one. So
# a type checker cannot know the type of a combination.
class Formula(_Shape2D, _Shape3D):
    def __init__(self, formula: str, low: Sequence[float], high: Sequence[float]) -> None: ...
    def unclear_cells(self) -> NDArray[np.float64]: ...
    def __or__(self, other: _Shape) -> Any: ...
    def __and__(self, other: _Shape) -> Any: ...
    def __sub__(self, other: _Shape) -> Any: ...

# Only StepFile makes these.
class CadSolid(_Shape3D):
    @property
    def name(self) -> str: ...
    @property
    def face_count(self) -> int: ...

class StepFile:
    def __init__(self, path: str | PathLike[str]) -> None: ...
    @property
    def solids(self) -> list[CadSolid]: ...
    @property
    def unit(self) -> str | None: ...
