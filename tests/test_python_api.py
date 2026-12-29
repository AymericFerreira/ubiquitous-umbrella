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
    Mesh,
    Polygon,
    Rectangle,
    Sphere,
    Tetrahedron,
    Torus,
    Triangle,
    Triangle3D,
)

# The 8 corners of a box from (3, -7, 11) to (8, -5, 12), and its 6 faces.
BOX = [(x, y, z) for z in (11, 12) for y in (-7, -5) for x in (3, 8)]
BOX_FACES = [(0, 2, 3, 1), (4, 5, 7, 6), (0, 1, 5, 4), (2, 6, 7, 3), (0, 4, 6, 2), (1, 3, 7, 5)]
SQUARE = [(0, 0), (4, 0), (4, 4), (0, 4)]
HOLE = [(1, 1), (2, 1), (2, 3), (1, 3)]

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
    (Polygon(SQUARE, holes=[HOLE, [(3, 1), (3.5, 1), (3, 2)]]), (0, 0), (4, 4)),
    (Mesh(BOX, BOX_FACES), (3, -7, 11), (8, -5, 12)),
    (Mesh.convex_hull(BOX), (3, -7, 11), (8, -5, 12)),
    (Disk(1) | Rectangle((2, 1), center=(1, 0)), (-1, -1), (2, 1)),
    (Cuboid((2, 2, 1)) - Cylinder(0.5, 3), (-1, -1, -0.5), (1, 1, 0.5)),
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
def test_even_points(shape, low, high):
    for sample in (shape.sample_interior, shape.sample_surface):
        points = sample(1 << 16, seed=1, even=True)
        np.testing.assert_allclose(points.min(axis=0), low, atol=0.05)
        np.testing.assert_allclose(points.max(axis=0), high, atol=0.05)
        np.testing.assert_array_equal(points[:10], sample(10, seed=1, even=True))
        if sample == shape.sample_surface and type(shape).__name__.startswith("Combined"):
            continue  # These are still random points.
        assert not np.array_equal(points, sample(1 << 16, seed=1))
        # The mean must be much closer to the center than with random points.
        error = sample(1 << 12, seed=2, even=True).mean(axis=0) - points.mean(axis=0)
        assert (np.abs(error) < 0.2 * points.std(axis=0) / 64).all()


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
        (lambda: Polygon(SQUARE, holes=[[(1, 1), (2, 1)]]), "at least 3"),
        (lambda: Polygon(SQUARE, holes=[[(5, 5), (6, 5), (5, 6)]]), "inside"),
        (lambda: Polygon(SQUARE, holes=[HOLE, HOLE]), "overlap"),
        (lambda: Polygon(SQUARE, holes=HOLE), "holes must be a list"),
        (lambda: Mesh(BOX, []), "at least one face"),
        (lambda: Mesh([], BOX_FACES), "face 0 .* does not exist"),
        (lambda: Mesh(BOX, [(0, 1)]), "face 0 .* at least 3"),
        (lambda: Mesh(BOX, [(0, 1, 2), (0, 1, 8)]), "face 1 .* does not exist"),
        (lambda: Mesh(BOX, [(0, 1, 2), (2, 1, 0)]), "face 1 .* same vertices"),
        (lambda: Mesh(BOX, [(0, 1, 2, 7)]), "face 0 .* not flat"),
        (lambda: Mesh(BOX, [(0, 3, 1, 2)]), "face 0 .* cross"),
        (lambda: Mesh(BOX, [(0, 0, 1)]), "area"),
        (lambda: Mesh(BOX, [(0, 1, -1)]), "0 or more"),
        (lambda: Mesh(BOX, [(0, 1, 2.0)]), "vertex numbers"),
        (lambda: Mesh(BOX, [0, 1, 2]), "vertex numbers"),
        (lambda: Mesh(BOX, 3), "vertex numbers"),
        (lambda: Mesh(BOX, np.zeros((2, 3))), "integer array"),
        (lambda: Mesh(SQUARE, [(0, 1, 2)]), "groups of 3"),
        (lambda: Mesh(BOX, BOX_FACES, join_corners=0), "distance"),
        (lambda: Mesh(BOX, BOX_FACES, join_corners=100), "smaller than the mesh"),
        (lambda: Mesh(BOX, BOX_FACES, join_corners=1.5), "face 1 .* fill_overlaps=True"),
        (lambda: Mesh(BOX, BOX_FACES[1:], fill_overlaps=True), "not closed.* close_holes"),
        (lambda: Mesh.convex_hull(BOX[:4]), "one plane"),
        (lambda: Mesh.convex_hull(BOX[:3]), "at least 4"),
        (lambda: Mesh.convex_hull([]), "at least 4"),
        (lambda: Mesh.convex_hull(SQUARE), "points must be groups of 3"),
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


def test_polygon_holes_are_empty():
    square = Polygon(SQUARE, holes=[HOLE])
    x, y = square.sample_interior(50_000, seed=1).T
    assert not np.any((x > 1) & (x < 2) & (y > 1) & (y < 3))
    # The outline is 16 long, and the hole is 6 long.
    x, y = square.sample_surface(50_000, seed=1).T
    on_hole = (x > 0.5) & (x < 2.5) & (y > 0.5) & (y < 3.5)
    assert abs(on_hole.mean() - 6 / 22) < 0.01


def test_polygon_without_holes_stays_the_same():
    expected = Polygon(SQUARE).sample_interior(100, seed=1)
    for polygon in (Polygon(SQUARE, holes=None), Polygon(SQUARE, []), Polygon(vertices=SQUARE)):
        np.testing.assert_array_equal(polygon.sample_interior(100, seed=1), expected)


def test_mesh_input_types():
    triangles = [t for a, b, c, d in BOX_FACES for t in ((a, b, c), (a, c, d))]
    expected = Mesh(BOX, triangles).sample_interior(100, seed=1)
    for faces in (
        tuple(triangles),
        [list(t) for t in triangles],
        [np.array(t) for t in triangles],
        np.array(triangles),
        np.array(triangles, dtype=np.uint8),
        np.asfortranarray(triangles),
    ):
        for vertices in (BOX, np.array(BOX), np.array(BOX, dtype=np.float32)):
            mesh = Mesh(vertices, faces)
            np.testing.assert_array_equal(mesh.sample_interior(100, seed=1), expected)


def test_open_mesh_has_no_interior():
    no_lid = Mesh(BOX, BOX_FACES[:1] + BOX_FACES[2:])
    assert no_lid.sample_surface(1000, seed=1).shape == (1000, 3)
    for n in (0, 10, 40_000):
        with pytest.raises(ValueError, match="not closed.* edge between vertices 4 and 5"):
            no_lid.sample_interior(n)


def test_mesh_options():
    points = np.array(BOX, dtype=float)
    exact = Mesh(BOX, BOX_FACES).sample_interior(100, seed=1)

    # The last face has its own corners, and they are a little too far.
    cracked = np.concatenate([points, points[[1, 3, 7, 5]] + 1e-7])
    faces = [*BOX_FACES[:5], (8, 9, 10, 11)]
    with pytest.raises(ValueError, match="join_corners"):
        Mesh(cracked, faces).sample_interior(1)
    joined = Mesh(cracked, faces, join_corners=1e-6)
    np.testing.assert_array_equal(joined.sample_interior(100, seed=1), exact)

    closed = Mesh(BOX, BOX_FACES[:5], close_holes=True)
    np.testing.assert_array_equal(closed.sample_interior(100, seed=1), exact)

    # A second box, half a box farther along x. The two make a box 7.5 long.
    points = np.concatenate([points, points + (2.5, 0, 0)])
    faces = [*BOX_FACES, *(tuple(i + 8 for i in face) for face in BOX_FACES)]
    x = Mesh(points, faces, fill_overlaps=True).sample_interior(50_000, seed=1)[:, 0]
    assert abs(np.mean((x > 5.5) & (x < 8)) - 1 / 3) < 0.01
    x = Mesh(points, faces).sample_interior(50_000, seed=1)[:, 0]
    assert not np.any((x > 5.5) & (x < 8))

    with pytest.raises(TypeError):
        Mesh(BOX, BOX_FACES, 1e-6)


def test_convex_hull_ignores_points_inside():
    # Inside, on a face, on an edge, and a corner again.
    hull = Mesh.convex_hull([(4, -6, 11.5), (4, -6, 11), (4, -7, 11), *BOX, BOX[0]])
    points = hull.sample_interior(50_000, seed=1)
    np.testing.assert_allclose(points.mean(axis=0), (5.5, -6, 11.5), atol=0.03)
    # The variance of a uniform number is size² / 12.
    np.testing.assert_allclose(points.var(axis=0), (25 / 12, 4 / 12, 1 / 12), rtol=0.03)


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
