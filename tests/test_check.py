"""Checks the Python layer of the checker. The Rust tests check its answers."""

import numpy as np
import pytest

from ubiquitous_umbrella import Cuboid, Disk, Formula, Sphere, check


def crowded_poles(n):
    rng = np.random.default_rng(1)
    around, from_pole = rng.uniform(0, 2 * np.pi, n), rng.uniform(0, np.pi, n)
    return np.sin(from_pole) * np.cos(around), np.sin(from_pole) * np.sin(around), np.cos(from_pole)


def test_accepts_functions_and_arrays():
    rng = np.random.default_rng(1)

    def one_point():
        v = rng.normal(size=3)
        return v / np.linalg.norm(v)

    assert check(one_point, Sphere(), "surface", n=2000)
    assert check(Disk().sample_interior(5000, seed=1), Disk(), "interior")


def test_rejects_a_wrong_sampler():
    report = check(crowded_poles, Sphere(), "surface")
    assert report.verdict == "not uniform" and not report
    assert report.misplaced > 0.15 and "wrong place" in str(report)


def test_errors():
    with pytest.raises(ValueError, match="where"):
        check(crowded_poles, Sphere(), "inside")
    with pytest.raises(ValueError, match="2 coordinates"):
        check(crowded_poles, Disk(), "interior")


def test_calls_functions_in_the_right_way():
    ball = Sphere()
    n = 3000
    assert check(lambda *a: ball.sample_interior(*a), ball, "interior", n)
    # Three points at a time, as columns.
    assert check(lambda: tuple(ball.sample_interior(3).T), ball, "interior", n)
    with pytest.raises(TypeError, match="name"):
        check(lambda *, count: ball.sample_interior(count), ball, "interior")
    with pytest.raises(ValueError, match="100"):
        check(ball.sample_interior, ball, "interior", n=0)


@pytest.mark.parametrize(
    "shape",
    [
        Disk() | Disk(center=(1, 0)),
        Cuboid() - Sphere(0.4),
        Formula("x^2 + 4*y^2 - 1", (-1, -1), (1, 1)),
        Formula("x^2 + y^2 + 4*z^2 - 1", (-1, -1, -1), (1, 1, 1)),
    ],
)
@pytest.mark.parametrize("where", ["interior", "surface"])
def test_accepts_right_points_of_combined_shapes_and_formulas(shape, where):
    sampler = shape.sample_interior if where == "interior" else shape.sample_surface
    assert check(lambda n: sampler(n, seed=1), shape, where, n=20_000)


def test_rejects_an_overlap_that_counts_twice():
    a, b = Disk(), Disk(center=(1, 0))

    def both(n):
        return np.concatenate([a.sample_interior(n // 2, seed=1), b.sample_interior(n // 2, seed=2)])

    report = check(both, a | b, "interior", n=20_000)
    assert report.verdict == "not uniform"
    # The common part is around (0.5, 0).
    assert abs(report.crowded.place[0] - 0.5) < 0.5
