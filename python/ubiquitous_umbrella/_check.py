"""Tells if any sampling function gives uniform points."""

from __future__ import annotations

import inspect
from dataclasses import dataclass

import numpy as np

TYPE_CHECKING = False
if TYPE_CHECKING:
    from collections.abc import Callable
    from typing import Literal

    from numpy.typing import ArrayLike, NDArray

    from ._core import _Shape


@dataclass(frozen=True)
class Density:
    """A region with too many or too few points."""

    place: tuple[float, ...]
    """The middle of the region."""
    times: float
    """The number of points in the region, divided by the right number."""


@dataclass(frozen=True)
class Report:
    """What `check` found. It is true in an `if` when no problem was found."""

    verdict: Literal["uniform", "too even", "repeated", "not uniform"]
    """
    - "uniform": no problem was found with this number of points.
    - "too even": the points cover the shape better than chance. This is normal
      for a grid or a spiral, but not for random points.
    - "repeated": many points are at exactly the same place.
    - "not uniform": some regions get too many points, and others too few.
    """
    p_value: float
    """The chance that a right sampler gives a difference this large."""
    misplaced: float
    """About the share of the points in the wrong place."""
    smallest_seen: float
    """
    An error over a large region can be missed when it moves a smaller share
    than this. A fine pattern can be missed even when it is larger.
    """
    crowded: Density
    """The region with the most points too many."""
    empty: Density
    """The region with the most points missing."""
    n: int
    """The number of points in the check."""

    def __bool__(self) -> bool:
        return self.verdict == "uniform"

    def __str__(self) -> str:
        if self.verdict == "uniform":
            return (
                f"Uniform: no problem found with {self.n} points. "
                f"An error over a large region that moves less than {self.smallest_seen:.1%} "
                f"of them can be missed."
            )
        if self.verdict == "too even":
            return (
                "Too even: the points cover the shape, but more evenly than random points. "
                "This is normal for a grid or a spiral."
            )
        places = (
            f"Near {_text(self.crowded.place)}, there are {self.crowded.times:.2g} times the "
            f"right number of points.\n"
            f"Near {_text(self.empty.place)}, there are {self.empty.times:.2g} times the "
            f"right number of points."
        )
        if self.verdict == "repeated":
            return f"Repeated: many points are at exactly the same place.\n{places}"
        share = f"about {self.misplaced:.0%}" if self.misplaced >= 0.01 else "less than 1%"
        return f"Not uniform: {share} of the points are in the wrong place.\n{places}"


def check(
    sampler: Callable[..., ArrayLike] | ArrayLike,
    shape: _Shape,
    where: Literal["interior", "surface"],
    n: int = 100_000,
) -> Report:
    """Check that points are uniform in or on a shape.

    ``sampler`` is a function or an array of points. A function with one
    required argument gets the number of points. A function without a required
    argument is called again and again, until there are ``n`` points. Points
    can be rows, columns, or a tuple such as ``(x, y, z)``.

    ``shape`` is the shape that the sampler promises, with the same sizes and
    the same center. For directions, it is ``Sphere()`` with ``"surface"``.

    A right sampler is refused about once in a million checks.
    """
    if where not in ("interior", "surface"):
        raise ValueError('where must be "interior" or "surface"')
    if callable(sampler) and n < 100:
        raise ValueError("n must be at least 100")
    dimensions = shape.sample_surface(0).shape[1]
    points = _collect(sampler, n, dimensions) if callable(sampler) else _rows(sampler, dimensions)
    verdict, p_value, misplaced, smallest_seen, crowded, empty = shape._check(
        points, where == "surface"
    )
    return Report(
        verdict,
        p_value,
        misplaced,
        smallest_seen,
        Density(tuple(crowded[0]), crowded[1]),
        Density(tuple(empty[0]), empty[1]),
        len(points),
    )


def _collect(sampler: Callable[..., ArrayLike], n: int, dimensions: int) -> NDArray[np.float64]:
    if _needs_a_number(sampler):
        return _rows(sampler(n), dimensions)
    parts = []
    found = 0
    while found < n:
        parts.append(_rows(sampler(), dimensions))
        if len(parts[-1]) == 0:
            raise ValueError("the sampler gives no points")
        found += len(parts[-1])
    return np.concatenate(parts)


def _needs_a_number(sampler: Callable[..., ArrayLike]) -> bool:
    try:
        parameters = inspect.signature(sampler).parameters.values()
    except (TypeError, ValueError):
        # Some functions written in C do not tell their arguments.
        return True
    if any(p.kind is p.KEYWORD_ONLY and p.default is p.empty for p in parameters):
        raise TypeError(
            "the sampler needs an argument with a name. "
            "Set it first, for example with a lambda"
        )
    kinds = (inspect.Parameter.POSITIONAL_ONLY, inspect.Parameter.POSITIONAL_OR_KEYWORD)
    required = [p for p in parameters if p.kind in kinds and p.default is p.empty]
    if len(required) > 1:
        raise TypeError(
            "the sampler must need at most one argument, the number of points. "
            "Set the others first, for example with a lambda"
        )
    # A function that takes anything, such as one with a decorator, most often
    # needs the number of points.
    return len(required) == 1 or any(p.kind is p.VAR_POSITIONAL for p in parameters)


def _rows(points: ArrayLike, dimensions: int) -> NDArray[np.float64]:
    if isinstance(points, tuple) and len(points) == dimensions and np.ndim(points[0]) == 1:
        # One array for each coordinate, such as (x, y, z).
        return np.column_stack([np.asarray(column, dtype=np.float64) for column in points])
    array = np.asarray(points, dtype=np.float64)
    if array.ndim == 1 and len(array) == dimensions:
        return array[np.newaxis]
    if array.ndim == 2:
        if array.shape[1] == dimensions:
            return array
        if array.shape[0] == dimensions:
            return array.T
    raise ValueError(
        f"the points must have {dimensions} coordinates each, "
        f"but the sampler gives an array of shape {array.shape}"
    )


def _text(place: tuple[float, ...]) -> str:
    return "(" + ", ".join(f"{v:.7g}" if abs(v) >= 100 else f"{v:.3g}" for v in place) + ")"
