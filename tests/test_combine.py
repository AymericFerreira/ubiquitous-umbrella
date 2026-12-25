"""Checks a | b, a & b and a - b, and what a shape knows about itself."""

import copy
import functools
import math
import operator
import pickle

import numpy as np
import pytest

from ubiquitous_umbrella import (
    Combined2D,
    Combined3D,
    Cuboid,
    Cylinder,
    Disk,
    Ellipsoid,
    Mesh,
    Polygon,
    Rectangle,
    Sphere,
    Torus,
    Triangle3D,
)

CORNERS = [(0, 0, 0), (3, 0, 0), (0, 4, 0), (0, 0, 2)]
FACES = [(0, 1, 2), (0, 1, 3), (0, 2, 3), (1, 2, 3)]


def test_sizes():
    for shape, interior, surface in [
        (Disk(2), 4 * math.pi, 4 * math.pi),
        (Rectangle((2, 3)), 6, 10),
        (Sphere(3), 36 * math.pi, 36 * math.pi),
        (Cuboid((2, 3, 4)), 24, 52),
        (Torus(3, 2), 24 * math.pi**2, 24 * math.pi**2),
        (Ellipsoid((3, 3, 3)), 36 * math.pi, 36 * math.pi),
        (Mesh.convex_hull(CORNERS), 4, 13 + 244**0.5 / 2),
        (Triangle3D(*CORNERS[:3]), 6, 12),
    ]:
        assert shape.interior_size() == pytest.approx(interior, rel=1e-13)
        assert shape.surface_size() == pytest.approx(surface, rel=1e-13)
        assert shape.interior_size_bounds() == (shape.interior_size(),) * 2


def test_unknown_sizes_have_bounds():
    mesh = Mesh(CORNERS, FACES)
    assert mesh.interior_size() is None
    low, high = mesh.interior_size_bounds()
    assert low <= 4 <= high
    both = Cuboid((2, 2, 2)) | Cuboid(center=(1, 1, 1))
    assert both.interior_size() is None and both.surface_size() is None
    assert both.interior_size_bounds() == (8, 9)
    open_mesh = Mesh(CORNERS, FACES[:2])
    assert open_mesh.interior_size() == 0


def test_bounds():
    low, high = Cylinder(2, 3, center=(1, 0, 0)).bounds()
    np.testing.assert_array_equal(low, (-1, -2, -1.5))
    np.testing.assert_array_equal(high, (3, 2, 1.5))
    assert Disk().bounds().shape == (2, 2)
    assert Disk().bounds().dtype == np.float64


def test_contains():
    disk = Disk(2, center=(1, 0))
    points = [(1, 1), (1, 2.1), (float("nan"), 0), (float("inf"), 0)]
    for same in (points, tuple(points), np.array(points), np.asfortranarray(points)):
        inside = disk.contains(same)
        assert inside.dtype == np.bool_ and inside.shape == (4,)
        assert inside.tolist() == [True, False, False, False]
    assert disk.contains([]).shape == (0,)
    assert disk.contains(np.empty((0, 2))).shape == (0,)
    # More than one block.
    points = np.random.default_rng(1).uniform(-1, 1, (100_000, 3))
    expected = np.linalg.norm(points, axis=1) <= 1
    np.testing.assert_array_equal(Sphere().contains(points), expected)


@pytest.mark.parametrize("points", [(1, 2, 3), [(1, 2)], np.zeros((2, 3, 3)), [("a", "b", "c")]])
def test_contains_with_bad_points(points):
    with pytest.raises(ValueError):
        Sphere().contains(points)


def test_operators():
    a, b = Sphere(), Sphere(center=(1, 0, 0))
    points = [(-0.5, 0, 0), (0.5, 0, 0), (1.5, 0, 0), (2.5, 0, 0)]
    for shape, expected in [
        (a | b, [True, True, True, False]),
        (a & b, [False, True, False, False]),
        (a - b, [True, False, False, False]),
        (b - a, [False, False, True, False]),
    ]:
        assert type(shape) is Combined3D
        assert shape.contains(points).tolist() == expected
        inside = shape.sample_interior(20_000, seed=1)
        assert shape.contains(inside).mean() > 0.999
        np.testing.assert_array_equal(inside, shape.sample_interior(20_000, seed=1))
        # Points on the surface are on one of the two spheres.
        x, y, z = shape.sample_surface(20_000, seed=1).T
        radii = [np.sqrt((x - center) ** 2 + y**2 + z**2) for center in (0, 1)]
        assert np.min(np.abs(np.subtract(radii, 1)), axis=0).max() < 1e-12


def test_flat_and_nested_shapes():
    frame = Polygon([(0, 0), (4, 0), (4, 4), (0, 4)]) - Rectangle((2, 2), center=(2, 2))
    assert type(frame) is Combined2D
    same = Polygon([(0, 0), (4, 0), (4, 4), (0, 4)], holes=[[(1, 1), (3, 1), (3, 3), (1, 3)]])
    points = np.random.default_rng(1).uniform(0, 4, (10_000, 2))
    np.testing.assert_array_equal(frame.contains(points), same.contains(points))
    with_dot = frame | Disk(0.5, center=(2, 2))
    x, y = with_dot.sample_surface(50_000, seed=1).T
    on_dot = np.abs(np.hypot(x - 2, y - 2) - 0.5) < 1e-9
    assert on_dot.mean() == pytest.approx(math.pi / (math.pi + 24), abs=0.01)


def test_a_shape_with_a_mesh():
    mesh = Mesh(CORNERS, FACES)
    rest = mesh - Sphere(0.5)
    # The ball takes one eighth of its volume away from the corner.
    expected = 4 - math.pi / 6 / 8
    low, high = rest.bounds()
    points = np.random.default_rng(1).uniform(low, high, (400_000, 3))
    volume = rest.contains(points).mean() * np.prod(high - low)
    assert volume == pytest.approx(expected, rel=0.02)
    inside = rest.sample_interior(20_000, seed=1)
    assert np.linalg.norm(inside, axis=1).min() > 0.5


def test_many_shapes():
    row = functools.reduce(operator.or_, [Disk(center=(i, 0)) for i in range(300)])
    np.testing.assert_array_equal(row.bounds(), [(-1, -1), (300, 1)])
    assert row.sample_surface(1000, seed=1).shape == (1000, 2)


@pytest.mark.parametrize(
    "create, message",
    [
        (lambda: Sphere() - Sphere(), "nothing is left"),
        (lambda: Cuboid() & Cuboid(center=(1, 0, 0)), "nothing is left"),
        (lambda: Mesh(CORNERS, FACES[:2]) | Sphere(), "not closed.* edge between vertices 0 and 2"),
        (lambda: Sphere() - Mesh(CORNERS, FACES[:2]), "not closed"),
        (lambda: Triangle3D(*CORNERS[:3]) | Sphere(), "no thickness"),
        (lambda: Sphere() | Sphere(1e-12), "too thin"),
        (lambda: Sphere() & Cuboid((5000, 5000, 5000)), "surface.* too small"),
        (lambda: Sphere(1e200) | Sphere(2e200), "too large or too small"),
        (lambda: Sphere(center=(1e10, 0, 0)), "too far from 0"),
    ],
)
def test_bad_combinations(create, message):
    with pytest.raises(ValueError, match=message):
        create()


def test_wrong_types():
    with pytest.raises(TypeError, match="2D shape with a 3D shape"):
        Disk() | Sphere()
    for other in (None, 1, "sphere", [Sphere()]):
        for operation in (operator.or_, operator.and_, operator.sub):
            with pytest.raises(TypeError, match="unsupported operand"):
                operation(Sphere(), other)
            with pytest.raises(TypeError, match="unsupported operand"):
                operation(other, Sphere())
    for kind in (Combined2D, Combined3D):
        with pytest.raises(TypeError):
            kind()


def test_combinations_behave_like_the_other_shapes():
    for shape in (Sphere(), Sphere() | Cuboid()):
        assert shape == shape and hash(shape) == hash(shape)
        with pytest.raises(TypeError):
            pickle.dumps(shape)
        with pytest.raises(TypeError):
            copy.deepcopy(shape)
    assert Sphere() != Sphere()
