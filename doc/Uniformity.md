# How to check that points are uniform

A picture can show a big mistake.
A small mistake is hard to see, so we also need a test with numbers.

## The idea: go back to the unit square

The unit square has sides from 0 to 1.
Uniform points in it are easy to check: each number is uniform between 0 and 1, and the two numbers are independent.

So we do the work in reverse.
We take each point of the shape and turn it back into numbers between 0 and 1.
If the points are uniform in the shape, these numbers fill the unit square evenly.
In 3D, we use 3 numbers and the unit cube.

For a [disk](Disk.md) of radius $R$, we use these two numbers:

- $a = r^2 / R^2$.
  This is the part of the area that is closer to the center than the point.
- $b = \theta / 2\pi$.
  This is the angle, as a part of a full turn.

Why $r^2$ and not $r$?
The numbers must measure area.
With $r / R$, the right method would fail the test.

![Left: the wrong method crowds one side of the unit square. Right: the right method fills it.](images/uniformity.png)

The top row shows the unit square.
The bottom row is a histogram of $a$: it counts the points in 10 equal parts.
Each part should get about the same number of points, shown by the dashed line.
On the left, the first part gets about 3 times too many.

## The test

Random points never fill the parts perfectly.
So how much difference is too much?
A statistical test answers this question.

We use two tests:

- The **Kolmogorov-Smirnov test** (KS test) checks one number alone.
  It finds the largest gap between the numbers and a perfect uniform spread.
- The **chi-square test** checks all the numbers together.
  It cuts the unit square into small cells and compares the count in each cell with the expected count.

We need both.
If $a$ and $b$ are always equal, each one alone looks perfect.
Only the second test sees that the points are on a diagonal line.

Each test gives a **p-value** between 0 and 1.
It answers this question: if the points are really uniform, how often would chance alone give a difference this large?
A tiny p-value means that chance is a bad explanation, so the method is probably wrong.

This example needs SciPy.
It accepts the right method and rejects the wrong one.

```python
import numpy as np
from scipy import stats


def looks_uniform(units, limit=0.001):
    """Checks that the rows of `units` fill the unit square or cube evenly."""
    n, dimensions = units.shape
    p_values = [stats.kstest(column, "uniform").pvalue for column in units.T]
    counts, _ = np.histogramdd(units, bins=6, range=[(0, 1)] * dimensions)
    p_values.append(stats.chisquare(counts.ravel()).pvalue)
    return min(p_values) > limit


def disk_to_unit_square(x, y, radius):
    a = (x**2 + y**2) / radius**2
    b = np.arctan2(y, x) / (2 * np.pi) + 0.5
    return np.column_stack([a, b])


rng = np.random.default_rng(42)
n = 100_000
radius = 2.5
angle = rng.uniform(0, 2 * np.pi, n)
u = rng.random(n)

for name, r in [("right", radius * np.sqrt(u)), ("wrong", radius * u)]:
    units = disk_to_unit_square(r * np.cos(angle), r * np.sin(angle), radius)
    print(name, looks_uniform(units))
# right True
# wrong False
```

You can check the points of the package in the same way:

```python
import numpy as np
from scipy import stats
from ubiquitous_umbrella import Disk

x, y = Disk(radius=2.5).sample_interior(100_000, seed=42).T
print(stats.kstest((x**2 + y**2) / 2.5**2, "uniform").pvalue > 0.001)  # True
```

## Check any function

The package can do this work for you, for all the shapes.
Give your sampling function to `check`, with the shape that it should fill:

```python
import numpy as np
from ubiquitous_umbrella import Sphere, check

rng = np.random.default_rng(42)


def directions(n):
    around = rng.uniform(0, 2 * np.pi, n)
    from_pole = rng.uniform(0, np.pi, n)  # wrong
    ring = np.sin(from_pole)
    return np.column_stack([ring * np.cos(around), ring * np.sin(around), np.cos(from_pole)])


report = check(directions, Sphere(), "surface")
print(report.verdict)  # not uniform
print(round(report.misplaced, 1))  # 0.2
```

`print(report)` says how many points are in the wrong place, and where the crowded and the empty regions are:

```text
Not uniform: about 21% of the points are in the wrong place.
Near (0.185, 0.246, -0.933), there are 2.7 times the right number of points.
Near (-0.641, 0.723, -0.155), there are 0.61 times the right number of points.
```

- The function can take the number of points, or give one point at each call.
- You can also give an array of points, for example from a file: `check(np.loadtxt("points.csv", delimiter=","), ...)`.
  So the code to check can be in any language.
- The shape must have the same sizes and the same center as your points.
- For directions, use `Sphere()` with `"surface"`.
- For random rotations, turn one fixed arrow with each rotation, and check the directions that you get.
  Try more than one arrow: a wrong method can look right for one of them.

`check` does not use the numbers of the table below.
It makes points with the package, and compares the two sets of points in two ways:

- It cuts the space into cells that should get the same number of points, and uses the chi-square test on the counts.
- It measures all the points along many directions, and from the center.
  Then it uses the KS test on these numbers.

It refuses a right function about once in a million checks.
It can miss small errors.
With 100 000 points, it can miss an error over a large region that moves less than about 1% of them.
It can also miss a very fine pattern, even a strong one, because the cells are larger than the pattern.

A grid or a spiral of points gives the answer "too even".
Such points cover the shape well, but they are not random.

In Rust, the function is `check_points`.

## The numbers for other shapes

| Shape | Numbers between 0 and 1 |
| --- | --- |
| [Rectangle](Rectangle.md) or [cuboid](Cuboid.md), interior | the position along each side, divided by its size |
| [Sphere](Sphere.md), surface | the height, as a part of the full height; the angle, as a part of a full turn |
| [Sphere](Sphere.md), interior | $r^3 / R^3$, and the two numbers of the surface |
| [Cylinder](Cylinder.md), interior | $r^2 / R^2$, the angle and the height |
| [Cone](Cone.md), interior | $t^3$, where $t$ is the distance from the tip as a share of the height; $r^2 / (t R)^2$; the angle |
| [Capsule](Capsule.md), surface | the height, as a part of the total length; the angle |
| [Capsule](Capsule.md), interior | the part of the volume below the point; the part of the area of its slice that is closer to the axis; the angle |
| [Ellipsoid](Ellipsoid.md), interior | divide x, y and z by their radii, then use the numbers of the sphere |
| [Ellipsoid](Ellipsoid.md), surface | the part of the area above the point, and the part of its strip before the point. There is no simple formula: add the areas of many small triangles. |
| [Torus](Torus.md), surface | $(\theta + \frac{r}{R} \sin\theta) / 2\pi$, where $\theta$ is the angle around the tube, from 0 to $2\pi$, and 0 is on the outer side; the angle around the ring |
| [Triangle](Triangle.md), interior | with $P = A + s (B - A) + t (C - A)$: $(s + t)^2$ and $t / (s + t)$ |
| [Tetrahedron](Tetrahedron.md), interior | $k^3$, where $k$ is the distance from A as a share of the way to the face BCD; the two numbers of the triangle for the slice at $k$ |
| [Polygon](Polygon.md), interior | the part of the area on the left of the point; the position in the vertical line through the point |
| Outline of a [rectangle](Rectangle.md), [triangle](Triangle.md) or [polygon](Polygon.md) | the distance along the outline, divided by its full length |

When you can, build these numbers in another way than the method that you test.
If both use the same wrong formula, the test can accept a wrong method.

## Three rules for a good test

1. **Test a wrong method too.**
   A test that accepts everything proves nothing.
   If your test accepts a method that you know is wrong, repair the test.
2. **Use a fixed seed.**
   A right method can fail by bad luck.
   With a limit of 0.001, each test rejects a right method about 1 time in 1000.
   A fixed seed always gives the same result.
3. **Use enough points, and a shape that is not special.**
   With few points, a small mistake is hidden.
   With a radius of 1 or with equal sides, some wrong methods become right.

A test that passes is not a proof.
It says only that this test found no problem with this number of points.
The math in the lessons gives the proof.

## Next

- [All lessons](../README.md#shapes-and-lessons)
