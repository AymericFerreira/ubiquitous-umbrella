"""Checks the solids of STEP files."""

import math
from pathlib import Path

import numpy as np
import pytest

from ubiquitous_umbrella import CadSolid, Combined3D, Cylinder, Sphere, StepFile

PLATE = Path(__file__).resolve().parent.parent / "doc" / "files" / "plate.step"


@pytest.fixture(scope="module")
def solids():
    return StepFile(PLATE).solids


def test_file():
    file = StepFile(str(PLATE))
    assert file.unit == "millimetre"
    assert [(s.name, s.face_count) for s in file.solids] == [("plate", 7), ("pin", 3)]
    assert all(isinstance(s, CadSolid) for s in file.solids)


def test_points(solids):
    plate, pin = solids
    inside = plate.sample_interior(100_000, seed=1)
    assert inside.shape == (100_000, 3) and inside.dtype == np.float64
    assert np.abs(inside).max(axis=0) == pytest.approx([20, 30, 5], rel=1e-3)
    assert np.hypot(inside[:, 0], inside[:, 1]).min() >= 12
    # The side has 2 * 30 of the area, and each end has 11.
    surface = pin.sample_surface(100_000, seed=1)
    radius = np.hypot(surface[:, 0], surface[:, 1])
    side = np.abs(radius - 11) < 1e-12
    assert side.mean() == pytest.approx(60 / (60 + 2 * 11), abs=0.006)
    assert np.isin(surface[~side, 2], [0, 30]).all()


def test_what_it_knows_about_itself(solids):
    plate, _ = solids
    assert plate.contains([(15, 0, 2), (0, 0, 2), (15, 0, 6)]).tolist() == [True, False, False]
    low, high = plate.bounds()
    np.testing.assert_allclose([low, high], [(-20, -30, 0), (20, 30, 5)], atol=1e-9)
    assert plate.interior_size() is None and plate.surface_size() is None
    low, high = plate.interior_size_bounds()
    assert low < 5 * (40 * 60 - math.pi * 12**2) < high


def test_seeds(solids):
    for sample in (solids[0].sample_interior, solids[0].sample_surface):
        np.testing.assert_array_equal(sample(1000, seed=3), sample(1000, seed=3))
        assert not np.array_equal(sample(1000), sample(1000))


def test_combinations(solids):
    plate, pin = solids
    both = plate | pin
    assert isinstance(both, Combined3D)
    assert both.contains([(15, 0, 2), (0, 0, 20), (11.5, 0, 2)]).tolist() == [True, True, False]
    filled = plate | Cylinder(radius=13, height=5, center=(0, 0, 2.5))
    assert filled.contains([(0, 0, 2)]).all()


def test_errors(tmp_path):
    with pytest.raises(FileNotFoundError):
        StepFile(tmp_path / "missing.step")
    bad = tmp_path / "bad.step"
    bad.write_text("solid cube")
    with pytest.raises(ValueError, match="not a STEP file"):
        StepFile(bad)
    # Without one of its faces, the solid is open.
    text = PLATE.read_text()
    start = text.index("CLOSED_SHELL('',(#")
    end = text.index(",", start + 18)
    bad.write_text(text[: start + 17] + text[end + 1 :])
    with pytest.raises(ValueError, match="do not close it"):
        StepFile(bad)
    with pytest.raises(TypeError):
        CadSolid()
