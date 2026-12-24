"""Checks the Python layer. The Rust tests check that points are uniform."""

import multiprocessing

import numpy as np
import pytest

from ubiquitous_umbrella import Disk, Sphere

SHAPES = [(Disk, (3.0, -7.0)), (Sphere, (3.0, -7.0, 11.0))]


@pytest.mark.parametrize("shape, center", SHAPES)
def test_points_are_in_and_on_the_shape(shape, center):
    s = shape(radius=2.5, center=center)
    inside = np.linalg.norm(s.sample_interior(50_000, seed=1) - center, axis=1)
    surface = np.linalg.norm(s.sample_surface(50_000, seed=1) - center, axis=1)
    assert 2.49 < inside.max() <= 2.5 + 1e-12
    np.testing.assert_allclose(surface, 2.5, rtol=1e-12)


@pytest.mark.parametrize("shape, center", SHAPES)
@pytest.mark.parametrize("n", [0, 1, 40_000])
def test_array_format(shape, center, n):
    for points in (shape().sample_interior(n), shape().sample_surface(n)):
        assert points.shape == (n, len(center))
        assert points.dtype == np.float64
        assert points.flags.c_contiguous and points.flags.writeable


@pytest.mark.parametrize("shape, _", SHAPES)
def test_seed(shape, _):
    s = shape()
    np.testing.assert_array_equal(s.sample_interior(10, seed=1), s.sample_interior(10, seed=1))
    assert not np.array_equal(s.sample_interior(10, seed=1), s.sample_interior(10, seed=2))
    assert not np.array_equal(s.sample_interior(10), s.sample_interior(10))


@pytest.mark.parametrize("shape, center", SHAPES)
def test_bad_values(shape, center):
    for radius in (0, -1, float("nan"), float("inf")):
        with pytest.raises(ValueError, match="radius"):
            shape(radius=radius)
    with pytest.raises(ValueError, match="center"):
        shape(center=[float("nan")] * len(center))
    with pytest.raises(ValueError):
        shape(center=[0.0])
    with pytest.raises(OverflowError):
        shape().sample_interior(-1)
    with pytest.raises((ValueError, MemoryError)):
        shape().sample_interior(2**62)


def _many_points(seed):
    return Sphere().sample_interior(100_000, seed=seed)


@pytest.mark.skipif(
    "fork" not in multiprocessing.get_all_start_methods(), reason="this system has no fork"
)
@pytest.mark.filterwarnings("ignore::DeprecationWarning")
def test_works_after_fork():
    # Threads do not survive a fork, so the child needs its own.
    expected = _many_points(1)
    with multiprocessing.get_context("fork").Pool(1) as pool:
        result = pool.apply_async(_many_points, (1,)).get(timeout=30)
    np.testing.assert_array_equal(result, expected)
