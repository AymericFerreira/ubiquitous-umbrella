from collections.abc import Iterable, Sequence

import numpy as np
from numpy.typing import ArrayLike, NDArray

class _Shape:
    def sample_interior(self, n: int, seed: int | None = None) -> NDArray[np.float64]: ...
    def sample_surface(self, n: int, seed: int | None = None) -> NDArray[np.float64]: ...
    def _check(
        self, points: ArrayLike, surface: bool
    ) -> tuple[
        str, float, float, float, tuple[list[float], float], tuple[list[float], float]
    ]: ...

class Disk(_Shape):
    def __init__(self, radius: float = 1.0, center: Sequence[float] = (0.0, 0.0)) -> None: ...

class Rectangle(_Shape):
    def __init__(
        self, size: Sequence[float] = (1.0, 1.0), center: Sequence[float] = (0.0, 0.0)
    ) -> None: ...

class Sphere(_Shape):
    def __init__(self, radius: float = 1.0, center: Sequence[float] = (0.0, 0.0, 0.0)) -> None: ...

class Cuboid(_Shape):
    def __init__(
        self, size: Sequence[float] = (1.0, 1.0, 1.0), center: Sequence[float] = (0.0, 0.0, 0.0)
    ) -> None: ...

class Triangle(_Shape):
    def __init__(self, a: Sequence[float], b: Sequence[float], c: Sequence[float]) -> None: ...

class Cylinder(_Shape):
    def __init__(
        self,
        radius: float = 1.0,
        height: float = 1.0,
        center: Sequence[float] = (0.0, 0.0, 0.0),
    ) -> None: ...

class Tetrahedron(_Shape):
    def __init__(
        self, a: Sequence[float], b: Sequence[float], c: Sequence[float], d: Sequence[float]
    ) -> None: ...

class Polygon(_Shape):
    def __init__(self, vertices: ArrayLike, holes: Iterable[ArrayLike] | None = None) -> None: ...

class Mesh(_Shape):
    def __init__(
        self, vertices: ArrayLike, faces: Iterable[Iterable[int]] | NDArray[np.integer]
    ) -> None: ...
    @staticmethod
    def convex_hull(points: ArrayLike) -> Mesh: ...

class Ellipsoid(_Shape):
    def __init__(
        self, radii: Sequence[float] = (1.0, 1.0, 1.0), center: Sequence[float] = (0.0, 0.0, 0.0)
    ) -> None: ...

class Torus(_Shape):
    def __init__(
        self,
        major_radius: float = 1.0,
        minor_radius: float = 0.5,
        center: Sequence[float] = (0.0, 0.0, 0.0),
    ) -> None: ...

class Cone(_Shape):
    def __init__(
        self,
        radius: float = 1.0,
        height: float = 1.0,
        center: Sequence[float] = (0.0, 0.0, 0.0),
    ) -> None: ...

class Capsule(_Shape):
    def __init__(
        self,
        radius: float = 1.0,
        height: float = 1.0,
        center: Sequence[float] = (0.0, 0.0, 0.0),
    ) -> None: ...

class Triangle3D(_Shape):
    def __init__(self, a: Sequence[float], b: Sequence[float], c: Sequence[float]) -> None: ...
