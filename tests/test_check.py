"""Checks the Python layer of the checker. The Rust tests check its answers."""

import numpy as np
import pytest

from ubiquitous_umbrella import Disk, Sphere, check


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
