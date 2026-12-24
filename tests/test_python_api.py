"""Checks the Python layer. The Rust tests check that points are uniform."""

import multiprocessing

import numpy as np
import pytest

from ubiquitous_umbrella import (
    Capsule,
    Cone,
    Cuboid,
    Cylinder,
    Disk,
    Ellipsoid,
    Polygon,
    Rectangle,
    Sphere,
    Tetrahedron,
    Torus,
    Triangle,
    Triangle3D,
)

# A shape, then the lowest and highest corner of the space it fills.
SHAPES = [
    (Disk(2.5, center=(3, -7)), (0.5, -9.5), (5.5, -4.5)),
    (Rectangle((5, 0.8), center=(3, -7)), (0.5, -7.4), (5.5, -6.6)),
    (Sphere(2.5, center=(3, -7, 11)), (0.5, -9.5, 8.5), (5.5, -4.5, 13.5)),
    (Cuboid((5, 0.8, 2), center=(3, -7, 11)), (0.5, -7.4, 10), (5.5, -6.6, 12)),
    (Triangle((3, -7), (8, -6), (4, -4.5)), (3, -7), (8, -4.5)),
    (Cylinder(2.5, 1.5, center=(3, -7, 11)), (0.5, -9.5, 10.25), (5.5, -4.5, 11.75)),
    (
        Tetrahedron((3, -7, 11), (5, -5.5, 11), (5, -7, 12), (3, -5.5, 12)),
        (3, -7, 11),
        (5, -5.5, 12),
    ),
    (Polygon([(3, -7), (8, -6.5), (6, -5.5), (7.5, -2), (5, -4), (2, -3)]), (2, -7), (8, -2)),
    (Ellipsoid((2.5, 0.4, 1), center=(3, -7, 11)), (0.5, -7.4, 10), (5.5, -6.6, 12)),
    (Torus(2, 0.5, center=(3, -7, 11)), (0.5, -9.5, 10.5), (5.5, -4.5, 11.5)),
    (Cone(0.8, 0.6, center=(3, -7, 11)), (2.2, -7.8, 10.7), (3.8, -6.2, 11.3)),
    (Capsule(1, 1.5, center=(3, -7, 11)), (2, -8, 9.25), (4, -6, 12.75)),
    (Triangle3D((3, -7, 11), (5, -6.5, 12), (3.5, -5.5, 10.5)), (3, -7, 10.5), (5, -5.5, 12)),
]
all_shapes = pytest.mark.parametrize(
    "shape, low, high", SHAPES, ids=lambda v: type(v).__name__ if hasattr(v, "sample_surface") else ""
)


@all_shapes
def test_points_fill_the_shape(shape, low, high):
    for points in (shape.sample_interior(50_000, seed=1), shape.sample_surface(50_000, seed=1)):
        np.testing.assert_allclose(points.min(axis=0), low, atol=0.05)
        np.testing.assert_allclose(points.max(axis=0), high, atol=0.05)


@all_shapes
@pytest.mark.parametrize("n", [0, 1, 40_000])
def test_array_format(shape, low, high, n):
    for points in (shape.sample_interior(n), shape.sample_surface(n)):
        assert points.shape == (n, len(low))
        assert points.dtype == np.float64
        assert points.flags.c_contiguous and points.flags.writeable


@all_shapes
def test_seed(shape, low, high):
    for sample in (shape.sample_interior, shape.sample_surface):
        np.testing.assert_array_equal(sample(10, seed=1), sample(10, seed=1))
        assert not np.array_equal(sample(10, seed=1), sample(10, seed=2))
        assert not np.array_equal(sample(10), sample(10))


@all_shapes
def test_bad_number_of_points(shape, low, high):
    with pytest.raises(OverflowError):
        shape.sample_interior(-1)
    with pytest.raises((ValueError, MemoryError)):
        shape.sample_interior(2**62)


@pytest.mark.parametrize(
    "create, message",
    [
        (lambda: Disk(radius=0), "radius"),
        (lambda: Disk(center=(0, float("nan"))), "center"),
        (lambda: Rectangle(size=(1, -1)), "size"),
        (lambda: Sphere(radius=float("inf")), "radius"),
        (lambda: Sphere(center=(0, 0)), "length"),
        (lambda: Cuboid(size=(1, 0, 1)), "size"),
        (lambda: Triangle((0, 0), (1, 1), (2, 2)), "one line"),
        (lambda: Triangle((0, 0), (1, 1), (0, float("nan"))), "vertices"),
        (lambda: Cylinder(radius=-1), "radius"),
        (lambda: Cylinder(height=0), "height"),
        (lambda: Tetrahedron((0, 0, 0), (1, 0, 0), (0, 1, 0), (1, 1, 0)), "one plane"),
        (lambda: Tetrahedron((0, 0, 0), (1, 0, 0), (0, 1, 0), (0, 0, float("inf"))), "vertices"),
        (lambda: Polygon([]), "at least 3"),
        (lambda: Polygon([(0, 0), (1, 0)]), "at least 3"),
        (lambda: Polygon([(0, 0), (1, 0), (0, float("nan"))]), "vertices"),
        (lambda: Polygon([(0, 0), (1, 1), (2, 2)]), "zero"),
        (lambda: Polygon([(0, 0), (1, 1), (1, 0), (0, 1)]), "cross"),
        (lambda: Polygon([(0, 0, 0), (1, 0, 0), (0, 1, 0)]), "pairs"),
        (lambda: Polygon([0, 0, 1, 0, 0, 1]), "pairs"),
        (lambda: Polygon([(0, 0), (1, 0), (0,)]), "sequence"),
        (lambda: Ellipsoid(radii=(1, 0, 1)), "radii"),
        (lambda: Ellipsoid(radii=(1, 1)), "length"),
        (lambda: Ellipsoid(center=(0, 0, float("inf"))), "center"),
        (lambda: Torus(major_radius=0), "radius"),
        (lambda: Torus(minor_radius=float("nan")), "radius"),
        (lambda: Torus(1, 2), "minor radius"),
        (lambda: Cone(radius=0), "radius"),
        (lambda: Cone(height=-1), "height"),
        (lambda: Capsule(radius=-1), "radius"),
        (lambda: Capsule(height=0), "height"),
        (lambda: Triangle3D((0, 0, 0), (1, 1, 1), (2, 2, 2)), "one line"),
        (lambda: Triangle3D((0, 0, 0), (1, 0, 0), (0, 1, float("nan"))), "vertices"),
    ],
)
def test_bad_shapes(create, message):
    with pytest.raises(ValueError, match=message):
        create()


def test_polygon_input_types():
    pairs = [(0, 0), (4, 0), (4, 3), (1, 1)]
    expected = Polygon(pairs).sample_interior(100, seed=1)
    spaced = np.zeros((8, 4))
    spaced[::2, 1:3] = pairs
    for vertices in (
        tuple(pairs),
        np.array(pairs),
        np.array(pairs, dtype=np.float32),
        np.asfortranarray(np.array(pairs, dtype=np.float64)),
        spaced[::2, 1:3],
    ):
        np.testing.assert_array_equal(Polygon(vertices).sample_interior(100, seed=1), expected)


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
