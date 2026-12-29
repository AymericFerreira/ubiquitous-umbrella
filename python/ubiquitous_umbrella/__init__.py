"""Uniform random points in and on geometric shapes."""

from __future__ import annotations

from ._core import (
    Capsule,
    Combined2D,
    Combined3D,
    Cone,
    Cuboid,
    Cylinder,
    Disk,
    Ellipsoid,
    Formula,
    Mesh,
    Polygon,
    Rectangle,
    Sphere,
    Tetrahedron,
    Torus,
    Triangle,
    Triangle3D,
)
from ._average import Average, average
from ._check import Density, Report, check

# Type checkers read this as true. Importing it from typing would cost time.
TYPE_CHECKING = False
if TYPE_CHECKING:
    import os
    from pathlib import Path

    from numpy.typing import ArrayLike

__all__ = [
    "Average",
    "Capsule",
    "Combined2D",
    "Combined3D",
    "Cone",
    "Cuboid",
    "Cylinder",
    "Density",
    "Disk",
    "Ellipsoid",
    "Formula",
    "Mesh",
    "Polygon",
    "Rectangle",
    "Report",
    "Sphere",
    "Tetrahedron",
    "Torus",
    "Triangle",
    "Triangle3D",
    "average",
    "check",
    "plot",
]


def plot(
    points: ArrayLike, path: str | os.PathLike[str] | None = None, open_browser: bool = True
) -> Path:
    """Show points in the browser, and return the path of the page.

    The points are an array of shape (n, 2) or (n, 3), such as the result of
    ``sample_interior``. The page is one HTML file that works without internet.

    Without a path, the page goes to a new file in the temporary folder.
    With a path, an old file with the same name is replaced.
    """
    # Most programs never plot, so they do not wait for this import.
    from ._plot import plot

    return plot(points, path, open_browser)
