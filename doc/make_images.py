"""Makes every picture of the lessons.

The wrong methods are written here with NumPy. The right methods use the
package. Seeds are fixed, so the pictures do not change between runs.

Install the package, numpy and matplotlib, then run:

    python doc/make_images.py
"""

from pathlib import Path

import matplotlib.pyplot as plt
import numpy as np

from ubiquitous_umbrella import (
    Capsule,
    Cone,
    Cuboid,
    Cylinder,
    Disk,
    Ellipsoid,
    Formula,
    Polygon,
    Rectangle,
    Sphere,
    Tetrahedron,
    Torus,
    Triangle,
)

IMAGES = Path(__file__).resolve().parent / "images"
MAX_BYTES = 250_000
SEED = 7
TAU = 2 * np.pi

WRONG = "#c2410c"
RIGHT = "#1d5fa8"
LINE = "#555555"

plt.rcParams.update(
    {
        "figure.facecolor": "white",
        "axes.facecolor": "white",
        "axes.edgecolor": "#999999",
        "axes.titlesize": 13,
        "axes.labelsize": 12,
        "font.size": 11,
        "text.color": "#222222",
        "axes.labelcolor": "#222222",
        "figure.constrained_layout.use": True,
    }
)


def save(fig, name):
    path = IMAGES / name
    fig.savefig(path, dpi=125, facecolor="white", bbox_inches="tight", pad_inches=0.15)
    plt.close(fig)
    size = path.stat().st_size
    assert size < MAX_BYTES, f"{name} is too large: {size} bytes"
    print(f"{name}: {size // 1000} KB")


def dots(ax, x, y, color, size=4):
    ax.scatter(x, y, s=size, color=color, linewidths=0, zorder=2)


def outline(ax, x, y, style="-"):
    ax.plot(x, y, style, color=LINE, linewidth=1, zorder=1)


def title(ax, text, color):
    ax.set_title(text, color=color, fontweight="bold")


def bare(ax, x_limit, y_limit):
    """Same scale on both axes, and no numbers."""
    ax.set_aspect("equal")
    ax.set_xlim(*x_limit)
    ax.set_ylim(*y_limit)
    ax.axis("off")


def circle(radius=1.0):
    angle = np.linspace(0, TAU, 300)
    return radius * np.cos(angle), radius * np.sin(angle)


def closed(corners):
    return np.vstack([corners, corners[:1]]).T


# Disk


def disk_interior():
    rng = np.random.default_rng(SEED)
    n = 3000
    r, angle = rng.random(n), rng.uniform(0, TAU, n)
    wrong = np.column_stack([r * np.cos(angle), r * np.sin(angle)])
    right = Disk().sample_interior(n, seed=SEED)

    fig, axes = plt.subplots(1, 2, figsize=(9, 4.8))
    for ax, points in zip(axes, (wrong, right)):
        outline(ax, *circle())
        bare(ax, (-1.05, 1.05), (-1.05, 1.05))
        dots(ax, *points.T, WRONG if points is wrong else RIGHT)
    title(axes[0], "Wrong: uniform distance", WRONG)
    title(axes[1], "Right: square root", RIGHT)
    save(fig, "disk_interior.png")


def disk_surface():
    rng = np.random.default_rng(SEED)
    n = 3000
    x = rng.uniform(-1, 1, n)
    wrong = np.column_stack([x, rng.choice([-1, 1], n) * np.sqrt(1 - x**2)])
    right = Disk().sample_surface(n, seed=SEED)

    sectors = 24
    middles = (np.arange(sectors) + 0.5) * TAU / sectors
    fig, axes = plt.subplots(1, 2, figsize=(9, 4.8))
    for ax, points in zip(axes, (wrong, right)):
        color = WRONG if points is wrong else RIGHT
        turn = np.arctan2(points[:, 1], points[:, 0]) % TAU
        counts, _ = np.histogram(turn, bins=sectors, range=(0, TAU))
        for middle, count in zip(middles, counts):
            # A bar outside the circle shows the number of points of its sector.
            # The circle itself shows only some points, or it would look full.
            start, end = 1.06, 1.06 + 0.4 * count / (n / sectors)
            half = 0.4 * TAU / sectors
            angle = middle + np.array([-half, half, half, -half])
            r = np.array([start, start, end, end])
            ax.fill(r * np.cos(angle), r * np.sin(angle), color=color, alpha=0.45, linewidth=0)
        outline(ax, *circle())
        bare(ax, (-1.85, 1.85), (-1.85, 1.85))
        dots(ax, *points[:300].T, color, size=7)
    title(axes[0], "Wrong: uniform x", WRONG)
    title(axes[1], "Right: uniform angle", RIGHT)
    save(fig, "disk_surface.png")


# Rectangle

RECTANGLE = np.array([4.0, 1.0])
CORNERS = np.array([[-2, -0.5], [2, -0.5], [2, 0.5], [-2, 0.5]])


def rectangle_interior():
    n = 1000
    x = np.random.default_rng(SEED).uniform(-2, 2, n)
    y = np.random.default_rng(SEED).uniform(-0.5, 0.5, n)
    right = Rectangle(RECTANGLE).sample_interior(n, seed=SEED)

    fig, axes = plt.subplots(1, 2, figsize=(10, 1.9))
    for ax in axes:
        outline(ax, *closed(CORNERS))
        bare(ax, (-2.1, 2.1), (-0.6, 0.6))
    dots(axes[0], x, y, WRONG)
    dots(axes[1], *right.T, RIGHT)
    title(axes[0], "Wrong: same seed for x and y", WRONG)
    title(axes[1], "Right: two independent numbers", RIGHT)
    save(fig, "rectangle_interior.png")


def rectangle_surface():
    rng = np.random.default_rng(SEED)
    n = 100
    side, t = rng.integers(4, size=n), rng.random(n)[:, None]
    wrong = CORNERS[side] * (1 - t) + CORNERS[(side + 1) % 4] * t
    right = Rectangle(RECTANGLE).sample_surface(n, seed=SEED)

    fig, axes = plt.subplots(1, 2, figsize=(10, 1.9))
    for ax, points in zip(axes, (wrong, right)):
        outline(ax, *closed(CORNERS))
        bare(ax, (-2.1, 2.1), (-0.6, 0.6))
        dots(ax, *points.T, WRONG if points is wrong else RIGHT, size=22)
    title(axes[0], "Wrong: same chance for each side", WRONG)
    title(axes[1], "Right: long sides get more points", RIGHT)
    save(fig, "rectangle_surface.png")


# Triangle

TRIANGLE = np.array([[0.0, 0.0], [4.0, 0.0], [1.0, 3.0]])


def triangle_frame(ax):
    outline(ax, *closed(TRIANGLE))
    bare(ax, (-0.35, 4.35), (-0.4, 3.4))
    for name, (x, y), (dx, dy) in zip(
        "ABC", TRIANGLE, ((-0.2, -0.15), (0.2, -0.15), (0, 0.22))
    ):
        ax.text(x + dx, y + dy, name, ha="center", va="center", fontsize=13)


def triangle_interior():
    rng = np.random.default_rng(SEED)
    n = 2000
    a, b, c = TRIANGLE
    s, t = rng.random((2, n, 1))
    toward_c = (1 - t) * (a + s * (b - a)) + t * c
    weights = rng.random((n, 3))
    divided = weights / weights.sum(axis=1, keepdims=True) @ TRIANGLE
    right = Triangle(a, b, c).sample_interior(n, seed=SEED)

    fig, axes = plt.subplots(1, 3, figsize=(12, 3.7))
    for ax, points in zip(axes, (toward_c, divided, right)):
        triangle_frame(ax)
        dots(ax, *points.T, RIGHT if points is right else WRONG)
    title(axes[0], "Wrong 1: from the edge AB to C", WRONG)
    title(axes[1], "Wrong 2: weights divided by their sum", WRONG)
    title(axes[2], "Right: fold the parallelogram", RIGHT)
    save(fig, "triangle_interior.png")


def triangle_fold():
    rng = np.random.default_rng(SEED)
    a, b, c = TRIANGLE
    s, t = rng.random((2, 300))
    outside = s + t > 1
    place = lambda s, t: a + np.outer(s, b - a) + np.outer(t, c - a)
    before = place(s, t)
    after = place(1 - s, 1 - t)

    fig, axes = plt.subplots(1, 2, figsize=(11, 3.9))
    for ax in axes:
        outline(ax, *closed(np.array([a, b, b + c - a, c])), style="--")
        outline(ax, *closed(TRIANGLE))
        bare(ax, (-0.35, 5.35), (-0.4, 3.4))
        dots(ax, *before[~outside].T, RIGHT, size=14)
        for name, (x, y) in zip("ABC", (a + (-0.2, -0.15), b + (0.2, -0.15), c + (-0.1, 0.22))):
            ax.text(x, y, name, ha="center", va="center", fontsize=13)
    dots(axes[0], *before[outside].T, WRONG, size=14)
    dots(axes[1], *after[outside].T, WRONG, size=14)
    middle = (b + c) / 2
    axes[1].plot(*middle, "o", color="#222222", markersize=6, zorder=3)
    example = np.argmax(np.where(outside, s + t, 0))
    axes[1].plot(*before[example], "o", markerfacecolor="white", color=WRONG, zorder=3)
    axes[1].annotate(
        "",
        after[example],
        before[example],
        arrowprops={"arrowstyle": "->", "color": "#222222", "linewidth": 1.3},
        zorder=3,
    )
    axes[0].set_title("Step 1: fill the parallelogram")
    axes[1].set_title("Step 2: turn the orange points around the black dot")
    save(fig, "triangle_fold.png")


def triangle_surface():
    rng = np.random.default_rng(SEED)
    n = 120
    corners = np.array([[0.0, 0.0], [4.0, 0.0], [0.0, 1.0]])
    edge, t = rng.integers(3, size=n), rng.random(n)[:, None]
    wrong = corners[edge] * (1 - t) + corners[(edge + 1) % 3] * t
    right = Triangle(*corners).sample_surface(n, seed=SEED)

    fig, axes = plt.subplots(1, 2, figsize=(10, 2.0))
    for ax, points in zip(axes, (wrong, right)):
        outline(ax, *closed(corners))
        bare(ax, (-0.1, 4.1), (-0.1, 1.1))
        dots(ax, *points.T, WRONG if points is wrong else RIGHT, size=22)
    title(axes[0], "Wrong: same chance for each edge", WRONG)
    title(axes[1], "Right: long edges get more points", RIGHT)
    save(fig, "triangle_surface.png")


# Sphere


def sphere_surface():
    rng = np.random.default_rng(SEED)
    n = 3500
    polar, angle = rng.uniform(0, np.pi, n), rng.uniform(0, TAU, n)
    wrong = np.column_stack(
        [np.sin(polar) * np.cos(angle), np.sin(polar) * np.sin(angle), np.cos(polar)]
    )
    right = Sphere().sample_surface(n, seed=SEED)

    fig, axes = plt.subplots(
        2, 2, figsize=(10, 6.7), gridspec_kw={"height_ratios": (2.6, 1)}
    )
    for (ball, flat), points in zip(axes.T, (wrong, right)):
        color = WRONG if points is wrong else RIGHT
        x, y, z = points.T
        front = y < 0
        outline(ball, *circle())
        bare(ball, (-1.05, 1.05), (-1.05, 1.05))
        dots(ball, x[front], z[front], color)

        dots(flat, np.arctan2(y, x) % TAU, z, color, size=3)
        flat.set_aspect("equal")
        flat.set_xlim(0, TAU)
        flat.set_ylim(-1, 1)
        flat.set_xticks([0, np.pi, TAU], ["0", "π", "2π"])
        flat.set_yticks([-1, 0, 1])
        flat.set_xlabel("angle around the axis")
        flat.set_ylabel("height z")
    title(axes[0, 0], "Wrong: uniform angle from the pole", WRONG)
    title(axes[0, 1], "Right: uniform height", RIGHT)
    save(fig, "sphere_surface.png")


def sphere_interior():
    rng = np.random.default_rng(SEED)
    n = 40_000
    direction = rng.normal(size=(n, 3))
    direction /= np.linalg.norm(direction, axis=1, keepdims=True)
    wrong = direction * rng.random((n, 1))
    right = Sphere().sample_interior(n, seed=SEED)

    fig, axes = plt.subplots(1, 2, figsize=(9, 4.8))
    for ax, points in zip(axes, (wrong, right)):
        x, y, z = points.T
        middle = np.abs(y) < 0.05
        outline(ax, *circle())
        bare(ax, (-1.05, 1.05), (-1.05, 1.05))
        dots(ax, x[middle], z[middle], WRONG if points is wrong else RIGHT)
    title(axes[0], "Wrong: uniform distance", WRONG)
    title(axes[1], "Right: cube root", RIGHT)
    save(fig, "sphere_interior.png")


# Solids seen from above and from one side


def camera(turn, tilt):
    """Returns the direction to the eye, and a function that makes points flat."""
    turn, tilt = np.radians(turn), np.radians(tilt)
    eye = np.array(
        [np.cos(tilt) * np.cos(turn), np.cos(tilt) * np.sin(turn), np.sin(tilt)]
    )
    across = np.array([-np.sin(turn), np.cos(turn), 0])
    screen = np.column_stack([across, np.cross(eye, across)])
    return eye, lambda points: (np.asarray(points) @ screen).T


def cuboid_surface():
    rng = np.random.default_rng(SEED)
    n = 3000
    size = np.array([4.0, 2.0, 0.6])
    eye, flat = camera(-58, 32)
    axis = rng.integers(3, size=n)
    unit = rng.uniform(-0.5, 0.5, (n, 3))
    rows = np.arange(n)
    unit[rows, axis] = np.copysign(0.5, unit[rows, axis])
    wrong = unit * size
    right = Cuboid(size).sample_surface(n, seed=SEED)

    fig, axes = plt.subplots(1, 2, figsize=(11, 3.6))
    for ax, points in zip(axes, (wrong, right)):
        near = np.sign(eye) * size / 2
        for i in range(3):  # the 3 faces that the eye can see
            j, k = (i + 1) % 3, (i + 2) % 3
            corners = np.tile(near, (5, 1))
            corners[:, j] = size[j] / 2 * np.array([-1, 1, 1, -1, -1])
            corners[:, k] = size[k] / 2 * np.array([-1, -1, 1, 1, -1])
            outline(ax, *flat(corners))
        seen = np.isclose(points, near).any(axis=1)
        bare(ax, (-2.3, 2.3), (-1.35, 1.35))
        dots(ax, *flat(points[seen]), WRONG if points is wrong else RIGHT)
    title(axes[0], "Wrong: same chance for each face", WRONG)
    title(axes[1], "Right: large faces get more points", RIGHT)
    save(fig, "cuboid_surface.png")


def cylinder_interior():
    rng = np.random.default_rng(SEED)
    n = 3000
    r, angle = rng.random(n), rng.uniform(0, TAU, n)
    z = rng.uniform(-1, 1, n)
    wrong = np.column_stack([r * np.cos(angle), r * np.sin(angle), z])
    right = Cylinder(radius=1, height=2).sample_interior(n, seed=SEED)

    fig, axes = plt.subplots(1, 2, figsize=(9, 4.8))
    for ax, points in zip(axes, (wrong, right)):
        outline(ax, *circle())
        bare(ax, (-1.05, 1.05), (-1.05, 1.05))
        dots(ax, *points[:, :2].T, WRONG if points is wrong else RIGHT)
    title(axes[0], "Wrong: uniform distance (top view)", WRONG)
    title(axes[1], "Right: square root (top view)", RIGHT)
    save(fig, "cylinder_interior.png")


def cylinder_surface():
    rng = np.random.default_rng(SEED)
    n = 3000
    radius, height = 1.0, 3.0
    eye, flat = camera(-90, 28)

    def place(r, angle, z):
        return np.column_stack([r * np.cos(angle), r * np.sin(angle), z])

    angle = rng.uniform(0, TAU, n)
    level = rng.uniform(-height / 2, height / 2, n)
    no_ends = place(radius, angle, level)
    part = rng.integers(3, size=n)  # the side, the bottom, the top
    r = np.where(part == 0, radius, radius * np.sqrt(rng.random(n)))
    z = np.choose(part, [level, -height / 2, height / 2])
    same_chance = place(r, angle, z)
    right = Cylinder(radius, height).sample_surface(n, seed=SEED)

    fig, axes = plt.subplots(1, 3, figsize=(12.5, 5.2))
    around = np.linspace(0, TAU, 300)
    front = np.linspace(np.pi, TAU, 150)
    for ax, points in zip(axes, (no_ends, same_chance, right)):
        outline(ax, *flat(place(radius, around, np.full(300, height / 2))))
        outline(ax, *flat(place(radius, front, np.full(150, -height / 2))))
        for x in (-radius, radius):
            outline(ax, *flat([[x, 0, -height / 2], [x, 0, height / 2]]))
        on_top = np.isclose(points[:, 2], height / 2)
        on_bottom = np.isclose(points[:, 2], -height / 2)
        facing = points[:, :2] @ eye[:2] > 0
        seen = on_top | (facing & ~on_bottom)
        bare(ax, (-1.4, 1.4), (-1.95, 1.95))
        dots(ax, *flat(points[seen]), RIGHT if points is right else WRONG)
    title(axes[0], "Wrong 1: no points on the ends", WRONG)
    title(axes[1], "Wrong 2: same chance for each part", WRONG)
    title(axes[2], "Right: share by area", RIGHT)
    save(fig, "cylinder_surface.png")


# Polygon

CROWN = np.array([[0.0, 0.0], [6.0, 0.0], [6.0, 3.0], [3.0, 0.6], [0.0, 3.0]])


def fold(corners, rng):
    """One uniform point in each triangle. `corners` has the shape (n, 3, D)."""
    s, t = rng.random((2, len(corners), 1))
    outside = s + t > 1
    s, t = np.where(outside, 1 - s, s), np.where(outside, 1 - t, t)
    a, b, c = corners.transpose(1, 0, 2)
    return a + s * (b - a) + t * (c - a)


def polygon_interior():
    rng = np.random.default_rng(SEED)
    n = 2000
    ears = CROWN[[[1, 2, 3], [0, 1, 3], [0, 3, 4]]]
    same_chance = fold(ears[rng.integers(3, size=n)], rng)
    fan = CROWN[[[0, 1, 2], [0, 2, 3], [0, 3, 4]]]
    areas = np.array([9.0, 2.7, 4.5])
    from_a = fold(fan[rng.choice(3, size=n, p=areas / areas.sum())], rng)
    right = Polygon(CROWN).sample_interior(n, seed=SEED)

    fig, axes = plt.subplots(1, 3, figsize=(13, 2.9))
    for ax, points in zip(axes, (same_chance, from_a, right)):
        for triangle in fan if points is from_a else ears:
            outline(ax, *closed(triangle), style=":")
        outline(ax, *closed(CROWN))
        bare(ax, (-0.35, 6.2), (-0.4, 3.1))
        dots(ax, *points.T, RIGHT if points is right else WRONG)
    axes[1].text(-0.2, -0.2, "A", ha="center", va="center", fontsize=13)
    title(axes[0], "Wrong 1: same chance for each triangle", WRONG)
    title(axes[1], "Wrong 2: all the triangles start at A", WRONG)
    title(axes[2], "Right: ears, picked by area", RIGHT)
    save(fig, "polygon_interior.png")


def polygon_ears():
    steps = [
        ("Not an ear: D is inside", [0, 1, 2], [0, 1, 2, 3, 4], WRONG),
        ("Cut the first ear, at C", [1, 2, 3], [0, 1, 2, 3, 4], RIGHT),
        ("Cut the next ear, at B", [0, 1, 3], [0, 1, 3, 4], RIGHT),
        ("The last triangle", [0, 3, 4], [0, 3, 4], RIGHT),
    ]
    shifts = [(-0.25, -0.25), (0.25, -0.25), (0.25, 0.25), (0, 0.4), (-0.25, 0.25)]
    fig, axes = plt.subplots(1, 4, figsize=(14, 2.5))
    for ax, (text, triangle, left, color) in zip(axes, steps):
        ax.fill(*CROWN.T, color="#eeeeee", zorder=0)
        ax.fill(*CROWN[triangle].T, color=color, alpha=0.4, linewidth=0, zorder=1)
        outline(ax, *closed(CROWN), style=":")
        outline(ax, *closed(CROWN[left]))
        ax.plot(*CROWN[left].T, "o", color="#222222", markersize=5, zorder=3)
        bare(ax, (-0.6, 6.6), (-0.6, 3.6))
        for i in left:
            x, y = CROWN[i] + shifts[i]
            ax.text(x, y, "ABCDE"[i], ha="center", va="center", fontsize=12)
        title(ax, text, color)
    save(fig, "polygon_ears.png")


# Tetrahedron


def tetrahedron_cuts():
    """Three cuts of a stick. The picture is a drawing, not a sample."""
    cuts = [0, 0.18, 0.55, 0.7, 1]
    colors = ["#1d5fa8", "#c2410c", "#4d7c0f", "#7e22ce"]
    fig, ax = plt.subplots(figsize=(9, 1.6))
    for name, color, start, end in zip("ABCD", colors, cuts, cuts[1:]):
        ax.fill_between([start, end], 0, 1, color=color, alpha=0.75, linewidth=0)
        ax.text(
            (start + end) / 2, 0.5, name, color="white", fontsize=15,
            fontweight="bold", ha="center", va="center",
        )
    for place, name in zip(cuts, ("0", "low", "middle", "high", "1")):
        ax.plot([place, place], [-0.12, 1.12], color="#222222", linewidth=1.5)
        ax.text(place, -0.22, name, ha="center", va="top", fontsize=12)
    ax.set_xlim(-0.03, 1.03)
    ax.set_ylim(-0.6, 1.15)
    ax.axis("off")
    save(fig, "tetrahedron_cuts.png")


def tetrahedron_interior():
    rng = np.random.default_rng(SEED)
    n = 60_000
    corners = np.array([[0, 0, 0], [4, 0, 0], [1, 3, 0], [1.5, 1, 3.0]])
    weights = rng.random((n, 4))
    wrong = weights / weights.sum(axis=1, keepdims=True) @ corners
    right = Tetrahedron(*corners).sample_interior(n, seed=SEED)

    fig, axes = plt.subplots(1, 3, figsize=(13, 4.0))
    _, flat = camera(-65, 18)
    for i in range(4):
        for j in range(i):
            outline(axes[0], *flat(corners[[i, j]]))
    # The slice is parallel to the face ABC, at 1/4 of the way to D.
    slice_corners = corners[:3] + (corners[3] - corners[:3]) / 4
    axes[0].fill(*flat(slice_corners), color="#999999", alpha=0.6, linewidth=0)
    axes[0].margins(0.1)
    axes[0].set_aspect("equal")
    axes[0].axis("off")
    axes[0].set_title("The slice that we look at")
    for ax, points in zip(axes[1:], (wrong, right)):
        near = np.abs(points[:, 2] - 0.75) < 0.03
        outline(ax, *closed(slice_corners[:, :2]))
        bare(ax, (0.2, 3.5), (0.1, 2.6))
        dots(ax, *points[near, :2].T, WRONG if points is wrong else RIGHT)
    for ax in axes:
        ax.set_anchor("N")  # puts the titles at the same height
    title(axes[1], "Wrong: weights divided by their sum", WRONG)
    title(axes[2], "Right: sorted cuts", RIGHT)
    save(fig, "tetrahedron_interior.png")


def tetrahedron_surface():
    rng = np.random.default_rng(SEED)
    n = 3000
    corners = np.array([[0, 0, 0], [4, 0, 0], [0, 3, 0], [0, 0, 1.0]])
    faces = np.array([[1, 2, 3], [0, 2, 3], [0, 1, 3], [0, 1, 2]])
    wrong = fold(corners[faces[rng.integers(4, size=n)]], rng)
    right = Tetrahedron(*corners).sample_surface(n, seed=SEED)

    # Cut the tetrahedron open and lay its faces flat. A flat view keeps the
    # areas right. The corner D is there 3 times, once for each cut face.
    a, b, c = corners[:3, :2]
    net = [[b, c, (3, 4)], [a, c, (-1, 0)], [a, b, (0, -1)], [a, b, c]]
    fig, axes = plt.subplots(1, 2, figsize=(10, 5.0))
    for ax, points in zip(axes, (wrong, right)):
        shares = np.column_stack([1 - points @ (1 / 4, 1 / 3, 1), points @ np.diag((1 / 4, 1 / 3, 1))])
        nearest = np.abs(shares).argmin(axis=1)
        bare(ax, (-1.35, 4.35), (-1.35, 4.35))
        for face, (corner_ids, place) in enumerate(zip(faces, net)):
            on_face = nearest == face
            outline(ax, *closed(np.array(place, dtype=float)))
            flat = shares[on_face][:, corner_ids] @ np.array(place, dtype=float)
            dots(ax, *flat.T, WRONG if points is wrong else RIGHT)
        for name, x, y in (
            ("A", -0.2, -0.2), ("B", 4.2, -0.15), ("C", -0.2, 3.15),
            ("D", 3.15, 4.15), ("D", -1.2, 0), ("D", 0, -1.2),
        ):
            ax.text(x, y, name, ha="center", va="center", fontsize=13)
    title(axes[0], "Wrong: same chance for each face", WRONG)
    title(axes[1], "Right: large faces get more points", RIGHT)
    save(fig, "tetrahedron_surface.png")


# Ellipsoid


def ellipse(a, b):
    x, y = circle()
    return a * x, b * y


def ellipsoid_stretch():
    angle = (np.arange(28) + 0.5) * TAU / 28
    x, y = np.cos(angle), np.sin(angle)
    fig, axes = plt.subplots(
        1, 2, figsize=(10, 3.0), gridspec_kw={"width_ratios": (1.1, 4.1)}
    )
    for ax, a in zip(axes, (1, 4)):
        outline(ax, *ellipse(a, 1))
        bare(ax, (-a - 0.08, a + 0.08), (-1.08, 1.08))
        dots(ax, a * x, y, "#222222", size=26)
    axes[0].set_title("Even gaps")
    axes[1].set_title("After stretching: small gaps at the ends, large gaps between")
    save(fig, "ellipsoid_stretch.png")


def ellipsoid_surface():
    n = 20_000  # the side view shows only the first 3000
    radii = np.array([4.0, 1.0, 1.0])
    directions = np.random.default_rng(SEED).normal(size=(n, 3))
    directions /= np.linalg.norm(directions, axis=1, keepdims=True)
    wrong = directions * radii
    right = Ellipsoid(radii).sample_surface(n, seed=SEED)

    fig, axes = plt.subplots(
        2, 2, figsize=(12, 3.9), gridspec_kw={"height_ratios": (2.1, 1)}
    )
    # The area of each strip, measured with many short pieces of its outline.
    x = np.linspace(-4, 4, 160_001)
    ring = np.sqrt(np.maximum(1 - (x / 4) ** 2, 0))
    pieces = np.pi * (ring[1:] + ring[:-1]) * np.hypot(np.diff(x), np.diff(ring))
    areas = pieces.reshape(16, -1).sum(axis=1)
    for (side, bars), points in zip(axes.T, (wrong, right)):
        color = WRONG if points is wrong else RIGHT
        shown = points[:3000]
        front = shown[:, 1] < 0
        outline(side, *ellipse(4, 1))
        bare(side, (-4.1, 4.1), (-1.05, 1.05))
        dots(side, *shown[front][:, [0, 2]].T, color)
        counts, _ = np.histogram(points[:, 0], bins=16, range=(-4, 4))
        density_bars(bars, np.linspace(-4, 4, 17), counts / areas * areas.sum() / n, color)
    title(axes[0, 0], "Wrong: stretched sphere", WRONG)
    title(axes[0, 1], "Right: keep points by area factor", RIGHT)
    save(fig, "ellipsoid_surface.png")


def density_bars(ax, edges, density, color):
    """Bars that show how crowded each part is. A fair part is at 1."""
    ax.stairs(density, edges, fill=True, color=color, alpha=0.45)
    ax.axhline(1, color="#222222", linestyle="--", linewidth=1.3)
    ax.set_xlim(edges[0] * 1.025, edges[-1] * 1.025)
    ax.set_ylim(0, 2.6)
    ax.set_xticks([])
    ax.set_yticks([0, 1, 2])
    ax.set_ylabel("crowding")
    ax.spines[["top", "right"]].set_visible(False)


# Torus


def torus_points(r, rng):
    """The wrong method: both angles are uniform."""
    n = len(r)
    tube, around = rng.uniform(0, TAU, (2, n))
    ring = 1.5 + r * np.cos(tube)
    return np.column_stack([ring * np.cos(around), ring * np.sin(around), r * np.sin(tube)])


def torus_surface():
    n = 5000
    wrong = torus_points(np.ones(n), np.random.default_rng(SEED))
    right = Torus(1.5, 1).sample_surface(n, seed=SEED)

    fig, axes = plt.subplots(1, 2, figsize=(9, 4.8))
    for ax, points in zip(axes, (wrong, right)):
        top = points[:, 2] > 0
        outline(ax, *circle(0.5))
        outline(ax, *circle(2.5))
        bare(ax, (-2.6, 2.6), (-2.6, 2.6))
        dots(ax, *points[top, :2].T, WRONG if points is wrong else RIGHT)
    title(axes[0], "Wrong: uniform angles (top view)", WRONG)
    title(axes[1], "Right: more points outside (top view)", RIGHT)
    save(fig, "torus_surface.png")


def torus_interior():
    rng = np.random.default_rng(SEED)
    n = 30_000
    wrong = torus_points(np.sqrt(rng.random(n)), rng)
    right = Torus(1.5, 1).sample_interior(n, seed=SEED)

    fig, axes = plt.subplots(1, 2, figsize=(9, 4.8))
    for ax, points in zip(axes, (wrong, right)):
        middle = np.abs(points[:, 2]) < 0.08
        outline(ax, *circle(0.5))
        outline(ax, *circle(2.5))
        bare(ax, (-2.6, 2.6), (-2.6, 2.6))
        dots(ax, *points[middle, :2].T, WRONG if points is wrong else RIGHT)
    title(axes[0], "Wrong: uniform disk in the tube", WRONG)
    title(axes[1], "Right: with the mirror trick", RIGHT)
    save(fig, "torus_interior.png")


def torus_mirror():
    """One cut through the tube. The picture is a drawing, not a sample."""
    fig, ax = plt.subplots(figsize=(8, 3.7))
    x, y = circle()
    outline(ax, 2 + x, y)
    ax.plot([0, 0], [-1.25, 1.25], "-.", color=LINE, linewidth=1.3)
    ax.plot([2, 2], [-1.1, 1.1], ":", color=LINE, linewidth=1.3)
    ax.text(0.08, 1.12, "axis of the ring", va="center")
    ax.text(2, 1.24, "middle of the tube", ha="center", va="center")
    ax.annotate("", (2, 0), (0, 0), arrowprops={"arrowstyle": "<->", "color": LINE})
    ax.text(0.5, 0.12, "R", ha="center", fontsize=13)
    ax.annotate("", (2.7, 0.5), (1.3, 0.5), arrowprops={"arrowstyle": "<->", "color": "#222222", "shrinkA": 7, "shrinkB": 7})
    ax.plot(1.3, 0.5, "o", color=WRONG, markersize=9)
    ax.plot(2.7, 0.5, "o", color=RIGHT, markersize=9)
    ax.text(1.65, 0.58, "d", ha="center", fontsize=13)
    ax.text(2.35, 0.58, "d", ha="center", fontsize=13)
    ax.annotate(
        "short ring:\nlength 2π(R - d)", (1.3, 0.5), (0.2, -0.75), color=WRONG,
        va="center", arrowprops={"arrowstyle": "-", "color": WRONG, "shrinkB": 6},
    )
    ax.annotate(
        "long ring:\nlength 2π(R + d)", (2.7, 0.5), (3.2, 0.95), color=RIGHT,
        va="center", arrowprops={"arrowstyle": "-", "color": RIGHT, "shrinkB": 6},
    )
    bare(ax, (-0.1, 4.6), (-1.3, 1.35))
    save(fig, "torus_mirror.png")


# Cone


def cone_points(from_tip, r, rng):
    """`from_tip` goes from 0 at the tip to 1 at the base."""
    angle = rng.uniform(0, TAU, len(from_tip))
    return np.column_stack([r * np.cos(angle), r * np.sin(angle), 1 - 2 * from_tip])


def cone_interior():
    rng = np.random.default_rng(SEED)
    n = 30_000
    from_tip = rng.random(n)
    wrong = cone_points(from_tip, from_tip * np.sqrt(rng.random(n)), rng)
    right = Cone(radius=1, height=2).sample_interior(n, seed=SEED)

    fig, axes = plt.subplots(1, 2, figsize=(9, 4.6))
    for ax, points in zip(axes, (wrong, right)):
        middle = np.abs(points[:, 1]) < 0.04
        outline(ax, *closed(np.array([[-1, -1], [1, -1], [0, 1]])))
        bare(ax, (-1.05, 1.05), (-1.05, 1.05))
        dots(ax, *points[middle][:, [0, 2]].T, WRONG if points is wrong else RIGHT)
    title(axes[0], "Wrong: uniform height", WRONG)
    title(axes[1], "Right: cube root", RIGHT)
    save(fig, "cone_interior.png")


def cone_surface():
    rng = np.random.default_rng(SEED)
    n = 3000
    share = np.sqrt(5) / (np.sqrt(5) + 1)
    on_side = rng.random(n) < share
    u = rng.random(n)
    r = np.where(on_side, u, np.sqrt(u))
    wrong = cone_points(np.where(on_side, u, 1), r, rng)
    right = Cone(radius=1, height=2).sample_surface(n, seed=SEED)

    fig, axes = plt.subplots(1, 2, figsize=(9, 4.6))
    for ax, points in zip(axes, (wrong, right)):
        seen = (points[:, 1] < 0) & (points[:, 2] > -1 + 1e-9)
        outline(ax, *closed(np.array([[-1, -1], [1, -1], [0, 1]])))
        bare(ax, (-1.05, 1.05), (-1.05, 1.05))
        dots(ax, *points[seen][:, [0, 2]].T, WRONG if points is wrong else RIGHT)
    title(axes[0], "Wrong: uniform height (side view)", WRONG)
    title(axes[1], "Right: square root (side view)", RIGHT)
    save(fig, "cone_surface.png")


# Capsule


def capsule_outline(ax, radius, height):
    angle = np.linspace(-np.pi / 2, np.pi / 2, 150)
    x, y = height / 2 + radius * np.cos(angle), radius * np.sin(angle)
    outline(ax, np.r_[x, -x, x[0]], np.r_[y, -y, y[0]])
    for end in (-height / 2, height / 2):
        outline(ax, [end, end], [-radius, radius], style=":")


def capsule_points(in_cylinder, r, height, rng):
    n = len(r)
    angle, level = rng.uniform(0, TAU, n), rng.uniform(-1, 1, n)
    ring = np.where(in_cylinder, r, r * np.sqrt(1 - level**2))
    z = np.where(
        in_cylinder, height / 2 * level, np.copysign(height / 2, level) + r * level
    )
    return np.column_stack([ring * np.cos(angle), ring * np.sin(angle), z])


def capsule_interior():
    rng = np.random.default_rng(SEED)
    n = 30_000
    radius, height = 1.0, 3.0
    in_cylinder = rng.random(n) < height / (height + 2 * radius)
    u = rng.random(n)
    r = np.where(in_cylinder, np.sqrt(u), np.cbrt(u))
    wrong = capsule_points(in_cylinder, r, height, rng)
    right = Capsule(radius, height).sample_interior(n, seed=SEED)

    # The volume of each slice, measured with many thin disks.
    z = np.linspace(-2.5, 2.5, 100_001)
    z = (z[1:] + z[:-1]) / 2
    areas = 1 - np.maximum(np.abs(z) - height / 2, 0) ** 2
    volumes = areas.reshape(20, -1).sum(axis=1)
    fig, axes = plt.subplots(
        2, 2, figsize=(12, 5.0), gridspec_kw={"height_ratios": (2.5, 1)}
    )
    for (side, bars), points in zip(axes.T, (wrong, right)):
        color = WRONG if points is wrong else RIGHT
        middle = np.abs(points[:, 1]) < 0.06
        capsule_outline(side, radius, height)
        bare(side, (-2.56, 2.56), (-1.05, 1.05))
        dots(side, *points[middle][:, [2, 0]].T, color)
        counts, _ = np.histogram(points[:, 2], bins=20, range=(-2.5, 2.5))
        density = counts / n / (volumes / volumes.sum())
        density_bars(bars, np.linspace(-2.5, 2.5, 21), density, color)
        bars.set_ylim(0, 1.6)
        bars.set_yticks([0, 1])
    title(axes[0, 0], "Wrong: shares of the surface", WRONG)
    title(axes[0, 1], "Right: shares of the volume", RIGHT)
    save(fig, "capsule_interior.png")


def capsule_surface():
    rng = np.random.default_rng(SEED)
    n = 3000
    radius, height = 1.0, 5.0
    on_side = rng.integers(3, size=n) == 0
    wrong = capsule_points(on_side, np.ones(n), height, rng)
    right = Capsule(radius, height).sample_surface(n, seed=SEED)

    fig, axes = plt.subplots(1, 2, figsize=(12, 2.4))
    for ax, points in zip(axes, (wrong, right)):
        front = points[:, 1] < 0
        capsule_outline(ax, radius, height)
        bare(ax, (-3.56, 3.56), (-1.05, 1.05))
        dots(ax, *points[front][:, [2, 0]].T, WRONG if points is wrong else RIGHT)
    title(axes[0], "Wrong: same chance for each part", WRONG)
    title(axes[1], "Right: share by area", RIGHT)
    save(fig, "capsule_surface.png")


# Uniformity


def combine_interior():
    rng = np.random.default_rng(SEED)
    n = 4000
    centers = np.array([[0.0, 0.0], [0.5, 0.0]])
    pick = rng.integers(2, size=n)
    twice = centers[pick] + Disk().sample_interior(n, seed=SEED)
    same_disk = twice.copy()
    for seed in range(100, 200):
        bad = (pick == 1) & (np.linalg.norm(same_disk, axis=1) < 1)
        same_disk[bad] = centers[1] + Disk().sample_interior(bad.sum(), seed=seed)
    right = (Disk() | Disk(center=centers[1])).sample_interior(n, seed=SEED)

    fig, axes = plt.subplots(1, 3, figsize=(12.5, 4.2))
    for ax, points in zip(axes, (twice, same_disk, right)):
        x, y = circle()
        outline(ax, x, y)
        outline(ax, x + centers[1][0], y)
        bare(ax, (-1.05, 1.55), (-1.05, 1.05))
        dots(ax, *points.T, RIGHT if points is right else WRONG, size=3)
    title(axes[0], "Wrong: both disks fill\ntheir common part", WRONG)
    title(axes[1], "Wrong: new tries\nin the same disk", WRONG)
    title(axes[2], "Right: start all over", RIGHT)
    save(fig, "combine_interior.png")


def formula_surface():
    rng = np.random.default_rng(SEED)
    n = 260
    x, y = rng.uniform((-3.5, -1.5), (3.5, 1.5), (400_000, 2)).T
    near = np.abs(x**2 / 9 + y**2 - 1) < 0.01
    layer = np.column_stack([x, y])[near][:n]
    right = Formula("x^2/9 + y^2 - 1", (-4, -2), (4, 2)).sample_surface(n, seed=SEED)

    fig, axes = plt.subplots(1, 2, figsize=(11, 2.9))
    for ax, points in zip(axes, (layer, right)):
        bare(ax, (-3.15, 3.15), (-1.15, 1.15))
        dots(ax, *points.T, WRONG if points is layer else RIGHT, size=9)
    title(axes[0], "Wrong: a thin layer", WRONG)
    title(axes[1], "Right: a height, corrected", RIGHT)
    save(fig, "formula_surface.png")


def uniformity():
    rng = np.random.default_rng(SEED)
    n = 3000
    r, angle = rng.random(n), rng.uniform(0, TAU, n)
    wrong = np.column_stack([r * np.cos(angle), r * np.sin(angle)])
    right = Disk().sample_interior(n, seed=SEED)

    fig, axes = plt.subplots(
        2, 2, figsize=(9, 7.4), gridspec_kw={"height_ratios": (2.4, 1)}
    )
    for (square, bars), points in zip(axes.T, (wrong, right)):
        color = WRONG if points is wrong else RIGHT
        x, y = points.T
        a, b = x**2 + y**2, np.arctan2(y, x) / TAU % 1
        dots(square, a, b, color)
        square.set_aspect("equal")
        square.set_xlim(0, 1)
        square.set_ylim(0, 1)
        square.set_xticks([0, 0.5, 1])
        square.set_yticks([0, 0.5, 1])
        square.set_ylabel("b: part of a full turn")
        bars.hist(a, bins=10, range=(0, 1), color=color, edgecolor="white")
        bars.axhline(n / 10, color="#222222", linestyle="--", linewidth=1.3)
        bars.set_xlim(0, 1)
        bars.set_ylim(0, 1080)
        bars.set_xticks([0, 0.5, 1])
        bars.set_xlabel("a: part of the area")
        bars.set_ylabel("points")
        bars.spines[["top", "right"]].set_visible(False)
    axes[1, 0].text(0.98, n / 10 + 35, "expected", ha="right")
    title(axes[0, 0], "Wrong method", WRONG)
    title(axes[0, 1], "Right method", RIGHT)
    save(fig, "uniformity.png")


def even_disk():
    n = 512
    fig, axes = plt.subplots(1, 2, figsize=(9, 4.8))
    for ax, even in zip(axes, (False, True)):
        outline(ax, *circle())
        bare(ax, (-1.05, 1.05), (-1.05, 1.05))
        points = Disk().sample_interior(n, seed=SEED, even=even)
        ax.scatter(*points.T, s=9, color=RIGHT if even else LINE, linewidths=0)
    title(axes[0], "Random points", LINE)
    title(axes[1], "Even points", RIGHT)
    save(fig, "even_disk.png")


if __name__ == "__main__":
    IMAGES.mkdir(exist_ok=True)
    disk_interior()
    disk_surface()
    rectangle_interior()
    rectangle_surface()
    triangle_interior()
    triangle_fold()
    triangle_surface()
    sphere_surface()
    sphere_interior()
    cuboid_surface()
    cylinder_interior()
    cylinder_surface()
    polygon_interior()
    polygon_ears()
    tetrahedron_cuts()
    tetrahedron_interior()
    tetrahedron_surface()
    ellipsoid_stretch()
    ellipsoid_surface()
    torus_surface()
    torus_interior()
    torus_mirror()
    cone_interior()
    cone_surface()
    capsule_interior()
    capsule_surface()
    combine_interior()
    formula_surface()
    uniformity()
    even_disk()
