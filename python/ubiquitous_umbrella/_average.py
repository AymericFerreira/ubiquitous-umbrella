"""The average of a function over a shape, from few evaluations."""

from __future__ import annotations

import operator
from dataclasses import dataclass

import numpy as np

TYPE_CHECKING = False
if TYPE_CHECKING:
    from collections.abc import Callable
    from typing import Literal

    from numpy.typing import ArrayLike, NDArray

    from ._core import _Shape


@dataclass(frozen=True)
class Average:
    """The answer of `average`."""

    value: float
    """The average of the function over the shape."""
    error: float
    """
    The error bar. The exact average is between ``value - error`` and
    ``value + error`` in about 99% of the cases.
    """
    evaluations: int
    """How many points were given to the function."""
    reached: bool
    """
    Tells if the error bar is as small as you asked, with enough points for
    ``smallest_detail``.
    """
    smallest_detail: float
    """
    A detail that takes a smaller share of the shape than this can be missed.
    The error bar does not know about it.
    """

    def __str__(self) -> str:
        text = f"{self.value:.12g} +/- {self.error:.2g}, from {self.evaluations} evaluations"
        return text if self.reached else f"{text}. This is not as precise as you asked"


def average(
    function: Callable[[NDArray[np.float64]], ArrayLike],
    shape: _Shape,
    where: Literal["interior", "surface"] = "interior",
    error: float = 0.001,
    *,
    absolute_error: float = 0.0,
    smallest_detail: float = 1.0,
    most_evaluations: int = 1 << 20,
    seed: int | None = None,
) -> Average:
    """Compute the average of a function over a shape.

    ``function`` gets an array with one point per row, and returns one number
    for each point. It is called a few times, with more and more points. The
    number of points is chosen for you. A smooth function often needs only 256.

    ``error`` is the largest error, as a share of the answer: 0.001 is 0.1%.
    When the answer can be close to 0, also give ``absolute_error``, in the
    unit of the answer. It is enough to reach one of the two.

    A tiny peak that no point hits cannot be seen. When your function can have
    one, give its size in ``smallest_detail``, as a share of the shape. Then
    there are enough points to hit it in 99% of the cases.

    ``reached`` is false in the answer when this was not possible. Either the
    search needed more than ``most_evaluations``, or more of them would not help.
    On the surface of combined shapes and formulas, this happens for errors
    near 0.1%. On other shapes, it happens for errors near 0.0001%.
    """
    if where not in ("interior", "surface"):
        raise ValueError('where must be "interior" or "surface"')
    if not hasattr(shape, "_average"):
        raise TypeError(f"the second argument must be a shape, not {type(shape).__name__}")

    def values(points: NDArray[np.float64]) -> NDArray[np.float64]:
        n = len(points)
        result = np.asarray(function(points))
        if np.iscomplexobj(result):
            raise TypeError("the function must return real numbers, not complex ones")
        result = result.astype(np.float64)
        if result.ndim == 0:
            # A constant function, such as lambda points: 1.
            return np.full(n, result)
        if result.shape != (n,):
            raise ValueError(
                f"the function must return one number for each point: it got {n} points, and "
                f"returned an array of shape {result.shape}"
            )
        return np.ascontiguousarray(result)

    wanted = (
        float(error),
        float(absolute_error),
        float(smallest_detail),
        operator.index(most_evaluations),
        seed,
    )
    return Average(*shape._average(values, where == "surface", wanted))
