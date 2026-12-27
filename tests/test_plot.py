"""Checks the page that plot writes. The tests in web/ check how it looks."""

import base64
import json
import re
import subprocess
import sys

import numpy as np
import pytest

import ubiquitous_umbrella._plot
from ubiquitous_umbrella import Disk, Sphere, plot


@pytest.fixture(autouse=True)
def opened(monkeypatch):
    """No test may open a real browser. Holds the addresses to open."""
    addresses = []
    monkeypatch.setattr("webbrowser.open", lambda url: addresses.append(url) or True)
    return addresses


def read(path):
    """Returns the information and the points of a page."""
    page = path.read_text(encoding="utf-8")
    info = re.findall(r'<script type="application/json" id="info">(.*)</script>', page)
    blocks = re.findall(r'<script type="text/base64">(.*)</script>', page)
    assert len(info) == 1
    assert "<!--" + "POINTS-->" not in page
    info = json.loads(info[0])
    points = np.frombuffer(b"".join(map(base64.b64decode, blocks)), "<f4")
    return info, points.reshape(-1, info["dimensions"])


def restore(info, points):
    low, high = np.array(info["low"]), np.array(info["high"])
    scale = max((high / 2 - low / 2).max(), 0) or 1
    return low / 2 + high / 2 + points.astype(np.float64) * scale


@pytest.mark.parametrize("shape", [Disk(2, center=(3, -7)), Sphere(2, center=(3, -7, 11))])
def test_page_holds_all_the_points(shape, tmp_path):
    # More than one block.
    points = shape.sample_interior(1_000_000, seed=1)
    path = plot(points, tmp_path / "points.html", open_browser=False)
    assert path == tmp_path / "points.html"
    info, found = read(path)
    assert (info["count"], info["dimensions"]) == points.shape
    assert np.abs(found).max() == 1
    np.testing.assert_allclose(restore(info, found), points, atol=1e-6)


def test_page_needs_nothing_else(tmp_path):
    page = plot([[0, 0]], tmp_path / "a.html", open_browser=False).read_text(encoding="utf-8")
    # The only address is the name of a format, and nobody loads it.
    assert set(re.findall(r"https?://[^\"'`\s]+", page)) <= {"http://www.w3.org/1999/xhtml"}
    assert not re.search(r"<(script|img|iframe)[^>]* src=|<link[^>]* href=\"(?!data:)", page)


def test_opens_the_browser_only_when_asked(opened, tmp_path):
    points = np.zeros((3, 2))
    plot(points, tmp_path / "a.html", open_browser=False)
    assert opened == []
    path = plot(points, str(tmp_path / "a b.html"))
    assert opened == [path.as_uri()]


def test_says_when_there_is_no_browser(monkeypatch, tmp_path):
    monkeypatch.setattr("webbrowser.open", lambda url: False)
    with pytest.warns(UserWarning, match="no browser found.*a.html"):
        plot([[0, 0]], tmp_path / "a.html")


def test_path_is_optional(monkeypatch, tmp_path):
    monkeypatch.setattr("tempfile.tempdir", str(tmp_path))
    first, second = plot([[0, 0]]), plot([[0, 0]])
    assert first != second
    assert first.parent == second.parent == tmp_path
    assert first.suffix == ".html"


@pytest.mark.parametrize(
    "dtype", ["f2", "f4", "f8", "g", ">f8", "i1", "i4", "i8", "u1", "u8"]
)
def test_number_types(dtype, tmp_path):
    points = np.array([[1, 2, 3], [4, 5, 7], [0, 2, 1]], dtype=dtype)
    for same in (points, np.asfortranarray(points), points[::-1][::-1]):
        info, found = read(plot(same, tmp_path / "a.html"))
        np.testing.assert_allclose(restore(info, found), points.astype(float), atol=1e-6)


@pytest.mark.parametrize("shape", [(0, 2), (0, 3)])
def test_no_points(shape, tmp_path):
    info, found = read(plot(np.empty(shape), tmp_path / "a.html"))
    assert info["count"] == 0 and found.shape == shape


def test_one_point_and_equal_points(tmp_path):
    for n in (1, 5):
        info, found = read(plot(np.full((n, 3), 7.5), tmp_path / "a.html"))
        assert not found.any() and info["low"] == info["high"] == [7.5] * 3


def test_points_far_from_zero(tmp_path):
    # A float32 cannot tell these points apart without moving them first.
    points = Sphere(1).sample_surface(1000, seed=1) + 1e9
    info, found = read(plot(points, tmp_path / "a.html"))
    np.testing.assert_allclose(np.linalg.norm(found, axis=1), 1, atol=1e-2)
    np.testing.assert_allclose(restore(info, found), points, rtol=0, atol=1e-6)


@pytest.mark.parametrize("size", [1.7e308, 1e-300])
def test_huge_and_tiny_points(size, tmp_path):
    corners = np.array([[-1, -1], [1, 1], [0, 0.5]])
    _, found = read(plot(corners * size, tmp_path / "a.html"))
    np.testing.assert_allclose(found, corners, atol=1e-6)


@pytest.mark.parametrize(
    "points, message",
    [
        ([], "shape"),
        ([1, 2, 3], "shape"),
        (np.zeros((3, 4)), r"\(n, 2\) or \(n, 3\), not \(3, 4\)"),
        (np.zeros((3, 1)), "shape"),
        (np.zeros((2, 3, 3)), "shape"),
        ([[0, float("nan")]], "finite"),
        ([[0, float("inf")], [0, 1]], "finite"),
        ([[0, 1], [0, -float("inf")]], "finite"),
        ([["a", "b"]], "real numbers"),
        ([[1j, 2]], "real numbers"),
        ([[True, False]], "real numbers"),
    ],
)
def test_bad_points(points, message, opened, tmp_path):
    with pytest.raises(ValueError, match=message):
        plot(points, tmp_path / "a.html")
    assert opened == [] and not (tmp_path / "a.html").exists()


def test_too_many_points(monkeypatch, tmp_path):
    # Zeros that share one place in memory, so this test needs none.
    points = np.broadcast_to(np.zeros(3), (120_000_000, 3))
    with pytest.raises(ValueError, match=r"120,000,000 points are too many.*points\[::3\]"):
        plot(points, tmp_path / "a.html")
    monkeypatch.setattr(ubiquitous_umbrella._plot, "MOST_POINTS", 10)
    plot(points[:10], tmp_path / "a.html")
    with pytest.raises(ValueError, match=r"points\[::2\]"):
        plot(points[:11], tmp_path / "a.html")


def test_import_does_not_load_the_page():
    code = (
        "import sys, ubiquitous_umbrella as u; u.plot; "
        "print([m for m in ('ubiquitous_umbrella._plot', 'webbrowser') if m in sys.modules])"
    )
    result = subprocess.run([sys.executable, "-c", code], capture_output=True, text=True, check=True)
    assert result.stdout.strip() == "[]"
