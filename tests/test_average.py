"""Checks the Python layer of average. The Rust tests check the answers more."""

import math
import threading

import numpy as np
import pytest

from ubiquitous_umbrella import Cuboid, Cylinder, Disk, Formula, Mesh, Sphere, average


def test_answer():
    ball = Sphere()
    answer = average(lambda p: np.exp(p[:, 2]), ball, seed=1)
    assert answer.reached
    assert answer.evaluations == 256
    assert answer.error <= 0.001 * answer.value
    assert abs(answer.value - 3 / math.e) <= answer.error
    assert answer.smallest_detail == pytest.approx(math.log(100) / 256)
    answer = average(lambda p: np.exp(p[:, 2]), ball, "surface", 1e-4, seed=1)
    assert abs(answer.value - math.sinh(1)) <= answer.error <= 1e-4 * answer.value


def test_other_shapes():
    drilled = Cuboid((2, 2, 1)) - Cylinder(0.5, 3)
    formula = Formula("x^2 + y^2 - 1", (-2, -2), (2, 2))
    for shape, exact in ((drilled, 1 / 12), (formula, 1 / 4), (Disk(), 1 / 4)):
        answer = average(lambda p: p[:, -1] ** 2, shape, error=0.01, seed=3)
        assert answer.reached and abs(answer.value - exact) <= answer.error


def test_function_runs_in_the_thread_of_the_user():
    threads = set()

    def function(points):
        threads.add(threading.get_ident())
        assert points.shape[1] == 3 and points.dtype == np.float64
        points[:] = 0  # Changing them must not matter.
        return np.ones(len(points))

    assert average(function, Sphere()).value == pytest.approx(1)
    assert threads == {threading.get_ident()}


def test_seed():
    def run(seed):
        return average(lambda p: np.cos(p[:, 0]), Sphere(), seed=seed)

    assert run(1) == run(1)
    assert run(1).value != run(2).value
    assert run(None).value != run(None).value


def test_results_can_be_lists_or_one_number():
    assert average(lambda p: 2, Disk()).value == pytest.approx(2)
    answer = average(lambda p: [x * x for x, y in p.tolist()], Disk(), seed=1)
    assert abs(answer.value - 0.25) <= answer.error


def test_text():
    answer = average(
        lambda p: p[:, 0] > 0.1, Disk(), error=1e-9, most_evaluations=300, seed=1
    )
    assert not answer.reached
    assert "from 256 evaluations" in str(answer) and "not as precise" in str(answer)


def test_errors():
    ball = Sphere()

    def fails(points):
        raise KeyError("mine")

    with pytest.raises(KeyError, match="mine"):
        average(fails, ball)
    with pytest.raises(ValueError, match="one number for each point"):
        average(lambda p: p, ball)
    with pytest.raises(ValueError, match="not a number"):
        average(lambda p: np.full(len(p), np.nan), ball)
    with pytest.raises(ValueError, match="one of the two errors must be more than 0"):
        average(lambda p: 1, ball, error=0)
    with pytest.raises(ValueError, match="smallest detail"):
        average(lambda p: 1, ball, smallest_detail=2)
    with pytest.raises(TypeError, match="not complex"):
        average(lambda p: 1j * p[:, 0], ball)
    with pytest.raises(TypeError, match="must be a shape, not list"):
        average(lambda p: 1, [ball])
    with pytest.raises(ValueError, match="where"):
        average(lambda p: 1, ball, "inside")
    with pytest.raises(ValueError, match="not closed"):
        average(lambda p: 1, Mesh([(0, 0, 0), (1, 0, 0), (0, 1, 0)], [(0, 1, 2)]))
