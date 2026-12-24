"""Makes every picture of the lessons.

The wrong methods are written here with NumPy. The right methods use the
package. Seeds are fixed, so the pictures do not change between runs.

Install the package, numpy and matplotlib, then run:

    python doc/make_images.py
"""

from pathlib import Path

import matplotlib.pyplot as plt
import numpy as np

from ubiquitous_umbrella import Cuboid, Cylinder, Disk, Rectangle, Sphere, Triangle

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


# Uniformity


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
    uniformity()
