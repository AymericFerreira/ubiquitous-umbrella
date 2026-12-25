# Combine shapes

You can make a new shape from two shapes.
There are three ways:

- **Union**, `a | b`: the points in `a`, or in `b`, or in both.
- **Intersection**, `a & b`: the points in both shapes.
  This is their common part.
- **Difference**, `a - b`: the points in `a` that are not in `b`.

This works in 2D and in 3D.

- **Interior**: all the points inside the new shape.
- **Surface**: the points on the boundary of the new shape.
  In 2D, this is its outline.

Read the [disk](Disk.md) lesson first: it explains rejection.

## With the package

```python
from ubiquitous_umbrella import Cuboid, Cylinder

block = Cuboid(size=(2, 2, 1))
drill = Cylinder(radius=0.5, height=3)
drilled = block - drill
inside = drilled.sample_interior(1000, seed=42)
surface = drilled.sample_surface(1000, seed=42)
print(inside.shape, surface.shape)  # (1000, 3) (1000, 3)
print(drilled.contains([(0, 0, 0), (0.8, 0, 0)]))  # [False  True]
```

The surface has the wall of the hole, but not the two disks where the drill goes in and out.

A new shape can be a part of another one.
Every shape can be a part, also a polygon or a closed mesh.

```python
from ubiquitous_umbrella import Disk, Rectangle

bar = Rectangle(size=(4, 1))
ends = Disk(1, center=(-2, 0)) | Disk(1, center=(2, 0))
holes = Disk(0.5, center=(-2, 0)) | Disk(0.5, center=(2, 0))
wrench = (bar | ends) - holes
print(wrench.sample_interior(1000, seed=42).shape)  # (1000, 2)
```

Some combinations give an error:

- Nothing is left, like in `a - a`.
  It is the same when almost nothing is left.
- The new surface is tiny next to the surfaces of the parts.
  For example, do not cut a small ball with a box that is 1000 times larger.
- A part has no interior or no thickness, like an open mesh or a `Triangle3D`.
- A part is much too thin or too small next to the other parts, or for its distance from 0.

## Interior

We use two disks that overlap.

### Two common wrong methods

**Wrong method 1.**
Pick one of the disks by its area, and then a point in it.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 100_000
centers = np.array([[0.0, 0.0], [0.5, 0.0]])  # both disks have a radius of 1


def disk_points(n):
    r, angle = np.sqrt(rng.random(n)), rng.uniform(0, 2 * np.pi, n)
    return np.column_stack([r * np.cos(angle), r * np.sin(angle)])


pick = rng.integers(2, size=n)  # the areas are equal
points = centers[pick] + disk_points(n)  # wrong
in_both = np.all([np.linalg.norm(points - c, axis=1) < 1 for c in centers], axis=0)
print(round(in_both.mean(), 1))  # 0.7, but the common part has only 0.5 of the area
```

Why is it wrong?
The common part gets points from both disks.
So it is twice as crowded as the rest.

**Wrong method 2.**
Refuse a point of the second disk when it is also in the first disk.
Then try again in the second disk, until a point is good.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 100_000
centers = np.array([[0.0, 0.0], [0.5, 0.0]])


def disk_points(n):
    r, angle = np.sqrt(rng.random(n)), rng.uniform(0, 2 * np.pi, n)
    return np.column_stack([r * np.cos(angle), r * np.sin(angle)])


pick = rng.integers(2, size=n)
points = centers[pick] + disk_points(n)
while True:
    bad = (pick == 1) & (np.linalg.norm(points - centers[0], axis=1) < 1)
    if not bad.any():
        break
    points[bad] = centers[1] + disk_points(bad.sum())  # wrong: the same disk again
only_second = np.linalg.norm(points - centers[0], axis=1) >= 1
print(round(only_second.mean(), 1))  # 0.5, but this part has only 0.2 of the area
```

![Left: too many points where the disks overlap. Middle: too many points in the part that is only in the second disk. Right: points fill both disks evenly.](images/combine_interior.png)

Why is it wrong?
The common part now gets points only once, and this is good.
But half of the points must still land in the second disk.
Only a small part of this disk is left for them, so they are crowded there.

### The right method: start all over

Refuse the same points as in method 2.
But after a refused point, go back to the very start, and **pick a disk again**.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 100_000
centers = np.array([[0.0, 0.0], [0.5, 0.0]])


def disk_points(n):
    r, angle = np.sqrt(rng.random(n)), rng.uniform(0, 2 * np.pi, n)
    return np.column_stack([r * np.cos(angle), r * np.sin(angle)])


pick = rng.integers(2, size=n)
candidates = centers[pick] + disk_points(n)
bad = (pick == 1) & (np.linalg.norm(candidates - centers[0], axis=1) < 1)
points = candidates[~bad]
only_second = np.linalg.norm(points - centers[0], axis=1) >= 1
print(round(only_second.mean(), 2))  # 0.24, like its share of the area
```

This code makes all the candidates first, and then keeps the good ones.
This is the same as starting over: a refused candidate is not replaced in its disk.

Why is it right?

1. Let $M$ be the sum of the two areas.
   Disk $i$ has the area $A_i$, and it is picked with the probability $A_i / M$.
2. Look at a very small piece of the picked disk, with the area $a$.
   A point lands in it with the probability $a / A_i$.
3. So one candidate lands in this piece with this probability:

```math
\frac{A_i}{M} \times \frac{a}{A_i} = \frac{a}{M}
```

4. The size of the disk is gone.
   Every small piece has the same chance per area.
5. A place in both disks would have this chance twice.
   We refuse it in the second disk, so it has it once, like all the others.

The number of points that you get is random.
To get exactly `n` points, make more candidates until you have enough.

### Another right method: count the shapes

Do not refuse all the points of the common part.
Count how many shapes hold the point.
If it is in $k$ shapes, keep it with the probability $1/k$.
The common part gets $k$ times too many candidates, and this removes exactly the extra ones.

- Good: no shape is more important than the others.
- Bad: you must test all the shapes for each point.
  With the first method, you can stop at the first earlier shape that holds the point.

### Another right method: a box around everything

Pick points in a box around both shapes, and keep those in the new shape.

- Good: it works for a union, an intersection and a difference, and you need only a test for "inside".
- Bad: it is slow when the shapes are far from each other, because most of the box is empty.

### Intersection and difference

These two are easier.
No place gets points twice, so rejection alone is enough.

- For $a - b$, make points in $a$, and refuse those in $b$.
- For $a \cap b$, make points in the smaller shape, and refuse those that are not in the other one.

### Combinations in combinations

Take $(a \cup b) - c$.
A candidate for $a \cup b$ is a point, or nothing.
If it is nothing, the candidate for the full shape is nothing too, and all starts over.

Then the chance per area is still $1/M$ everywhere, at each level.
So we never need the area of $a \cup b$.
This is lucky, because most of the time there is no formula for it.

## Surface

### A good idea that is often enough

The boundary of the new shape is made of pieces of the old boundaries.
For a union, keep the points of each boundary that are not inside the other shape.

This is right when the two boundaries only cross.
But it is wrong when they lie on each other.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 60_000
# Two squares with sides of 1. They share a side, at x = 1.
corners = np.array([[0.0, 0.0], [1.0, 0.0]])

pick = rng.integers(2, size=n)
side, t = rng.integers(4, size=n), rng.random(n)
x = np.choose(side, [t, t, 0, 1])
y = np.choose(side, [0, 1, t, t])
points = corners[pick] + np.column_stack([x, y])

other = corners[1 - pick]
inside_other = np.all((points > other) & (points < other + 1), axis=1)
kept = points[~inside_other]  # wrong
on_wall = (kept[:, 0] == 1) & (kept[:, 1] > 0) & (kept[:, 1] < 1)
print(round(on_wall.mean(), 2))  # 0.25, but the new shape has no wall there
```

The two squares together are one rectangle.
Their common side is not on the outline of this rectangle.
But its points are **on** the other square, not inside it, so nobody refuses them.

With rounding, it is worse: some points of the wall count as inside, and some do not.

### The right method: look at both sides

A point is on the boundary when one side of it is inside the new shape, and the other side is not.
So take a very small step to each side, and test both places.

- On the common wall of the two squares, both sides are inside.
  The point is refused.
- On the rest of the outline, only one side is inside.
  The point stays.

One trap is left.
Two boundaries can lie on each other with the inside on the **same** side.
For example, put a small box in the corner of a large box.
Then the wall is real, but both shapes give points there, so it is twice as crowded.
The rule is the same as for the interior: only the first shape keeps its points.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 200_000
step = 1e-9
# Two rectangles, from x = 0 to 2 and from x = 1 to 4. Both go from y = 0 to 1.
low, high = np.array([[0.0, 0.0], [1.0, 0.0]]), np.array([[2.0, 1.0], [4.0, 1.0]])
size = high - low


def inside(i, p):
    return np.all((p > low[i]) & (p < high[i]), axis=1)


# Pick a rectangle by its outline, then one of its sides by its length.
lengths = np.column_stack([size[:, 0], size[:, 0], size[:, 1], size[:, 1]]).ravel()
place = rng.choice(8, size=n, p=lengths / lengths.sum())
pick, side = place // 4, place % 4
unit = rng.random((n, 2))
axis = np.where(side < 2, 1, 0)  # the axis across the side
unit[np.arange(n), axis] = side % 2
points = low[pick] + size[pick] * unit
normal = np.zeros((n, 2))
normal[np.arange(n), axis] = 1

a, b = points + step * normal, points - step * normal
is_boundary = (inside(0, a) | inside(1, a)) != (inside(0, b) | inside(1, b))
first_also_ends = (pick == 1) & (inside(0, a) != inside(0, b))
kept = points[is_boundary & ~first_also_ends]
# The outline is 10 long. The common part, from x = 1 to 2, has 2 of it.
print(round(np.mean((kept[:, 0] > 1) & (kept[:, 0] < 2)), 2))  # 0.2
```

- Good: it is the same rule for a union, an intersection and a difference, also inside each other.
- Bad: the step has a size.
  A point closer than one step to a corner of the new shape can be kept or refused by mistake.

### How the package does it

1. For the interior, it uses the "start all over" method, at each level of the combination.
2. For the surface, it picks a part by the size of its surface, and then a point on it.
   It knows the direction across the surface at this point, and looks at both sides.
3. The step is about 0.0000000000001 times the largest coordinate.
   This is larger than the rounding errors, but much smaller than the parts.
   Two surfaces that are closer than this count as one.
4. A refused point always starts all over, with a new part.
5. When you create the combination, it tries some points first.
   If fewer than about 1 in 100 000 is good, you get an error, and not a program that never ends.

The size of the new shape is not known, so `interior_size()` gives `None`.
`interior_size_bounds()` gives two numbers, and the size is between them.

```python
from ubiquitous_umbrella import Cuboid

cube = Cuboid(size=(2, 2, 2))
print(cube.interior_size(), cube.surface_size())  # 8.0 24.0
both = cube | Cuboid(center=(1, 1, 1))
print(both.interior_size(), both.interior_size_bounds())  # None (8.0, 9.0)
```

If you need the size, you can estimate it.
Pick points in the box from `bounds()`, and count those that `contains` accepts.

```python
import numpy as np
from ubiquitous_umbrella import Sphere

rng = np.random.default_rng(42)
shape = Sphere(1) - Sphere(1, center=(1, 0, 0))
low, high = shape.bounds()
points = rng.uniform(low, high, (1_000_000, 3))
volume = shape.contains(points).mean() * np.prod(high - low)
print(abs(volume - 11 / 12 * np.pi) < 0.02)  # True
```

## Next

- [Mesh](Mesh.md): any solid with flat faces.
- [Polygon](Polygon.md): any flat shape with straight edges.
- [Uniformity](Uniformity.md): how to check that points are uniform.
- [All lessons](../README.md#shapes-and-lessons)
