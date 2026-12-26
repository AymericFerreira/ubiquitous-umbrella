"""Checks shapes given by a formula, in 2D and in 3D."""

import math

import numpy as np
import pytest

from ubiquitous_umbrella import Combined2D, Combined3D, Cuboid, Disk, Formula, Sphere

BALL = "x^2 + y^2 + z^2 - 1"
BOX = {"low": (-2, -2, -2), "high": (2, 2, 2)}


def test_ball():
    ball = Formula(BALL, **BOX)
    inside = ball.sample_interior(100_000, seed=1)
    assert inside.shape == (100_000, 3) and inside.dtype == np.float64
    radius = np.linalg.norm(inside, axis=1)
    assert radius.max() < 1
    # The volume inside a radius goes with its cube.
    assert abs(np.mean(radius**3) - 0.5) < 0.005
    surface = ball.sample_surface(100_000, seed=1)
    np.testing.assert_allclose(np.linalg.norm(surface, axis=1), 1, rtol=1e-13)
    # The area between two heights goes with their distance.
    assert np.abs(np.mean(surface, axis=0)).max() < 0.01
    assert np.abs(np.mean(surface**2, axis=0) - 1 / 3).max() < 0.005


def test_two_dimensions():
    disk = Formula("x^2 + y^2 - 1", (-2, -2), (2, 2))
    inside = disk.sample_interior(100_000, seed=1)
    assert inside.shape == (100_000, 2)
    assert abs(np.mean(np.sum(inside**2, axis=1)) - 0.5) < 0.005
    outline = disk.sample_surface(100_000, seed=1)
    np.testing.assert_allclose(np.linalg.norm(outline, axis=1), 1, rtol=1e-13)
    assert disk.bounds().shape == (2, 2)
    assert disk.unclear_cells().shape == (0, 2, 2)


def test_what_it_knows_about_itself():
    ball = Formula(formula=BALL, **BOX)
    assert ball.contains([(0, 0, 0), (0.9, 0.9, 0), (3, 0, 0)]).tolist() == [True, False, False]
    low, high = ball.bounds()
    assert np.all(low <= -1) and np.all(low >= -2) and np.all(high >= 1) and np.all(high <= 2)
    assert ball.interior_size() is None and ball.surface_size() is None
    low, high = ball.interior_size_bounds()
    assert 3.9 < low < 4 / 3 * math.pi < high < 4.4


def test_seeds():
    ball = Formula(BALL, **BOX)
    for sample in (ball.sample_interior, ball.sample_surface):
        points = sample(1000, seed=3)
        np.testing.assert_array_equal(points, sample(1000, seed=3))
        assert not np.array_equal(points, sample(1000, seed=4))
        assert not np.array_equal(sample(1000), sample(1000))


def test_unclear_cells():
    cones = Formula("x^2 + y^2 - z^2", (-1, -1, -1), (1, 1, 1))
    cells = cones.unclear_cells()
    assert cells.ndim == 3 and cells.shape[1:] == (2, 3)
    low, high = cells[:, 0], cells[:, 1]
    assert np.all(low <= 0) and np.all(high >= 0) and np.all(high - low < 1e-3)


def test_combinations():
    ball = Formula(BALL, **BOX)
    half = ball - Cuboid((4, 4, 4), center=(0, 0, 2))
    assert type(half) is Combined3D
    assert half.sample_interior(1000, seed=1)[:, 2].max() <= 0
    assert type(Cuboid() & ball) is Combined3D
    assert type(Sphere(1, center=(1, 0, 0)) | ball) is Combined3D
    disk = Formula("x^2 + y^2 - 1", (-2, -2), (2, 2))
    assert type(disk | Disk(1, center=(1, 0))) is Combined2D
    assert type(disk & disk) is Combined2D
    with pytest.raises(TypeError):
        disk | ball


@pytest.mark.parametrize(
    ("formula", "message"),
    [
        ("x +", "end"),
        ("x + a", '"a" at character 5'),
        ("x $ 1", "3"),
        ("sqrt(x) - 1", "root"),
        ("1/x", "0"),
        ("x^2 + y^2 + z^2 + 1", "empty"),
        ("-(x^2 + y^2 + z^2 - 1)^2", "clear"),
    ],
)
def test_wrong_formulas(formula, message):
    with pytest.raises(ValueError, match=message):
        Formula(formula, **BOX)


@pytest.mark.parametrize(
    ("low", "high"),
    [
        ((0, 0), (1, 1, 1)),
        ((0,), (1,)),
        ((0,) * 4, (1,) * 4),
        ((0, 0), (0, 1)),
        ((0, 0), (math.nan, 1)),
        ((0, 0), (math.inf, 1)),
    ],
)
def test_wrong_boxes(low, high):
    with pytest.raises(ValueError):
        Formula("x", low, high)


def test_z_needs_three_dimensions():
    with pytest.raises(ValueError, match="z"):
        Formula("x + z", (0, 0), (1, 1))
