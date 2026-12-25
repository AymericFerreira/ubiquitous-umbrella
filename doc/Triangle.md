# Triangle

A triangle has 3 corners: A, B and C.

- **Interior**: all the points inside the triangle.
- **Surface**: the points on its 3 edges.
  In 2D, "surface" means the outline of the shape.

## With the package

```python
from ubiquitous_umbrella import Triangle

triangle = Triangle((0, 0), (4, 0), (1, 3))
inside = triangle.sample_interior(1000, seed=42)
outline = triangle.sample_surface(1000, seed=42)
print(inside.shape, outline.shape)  # (1000, 2) (1000, 2)
```

Each row is one point: x, then y.

## Interior

### Two common wrong methods

**Wrong method 1.**
Pick a uniform place on the edge AB.
Then walk from this place toward C, and stop at a uniform place on the way.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
a, b, c = np.array([[0.0, 0.0], [4.0, 0.0], [1.0, 3.0]])

s, t = rng.random((2, n, 1))
on_ab = a + s * (b - a)
points = on_ab + t * (c - on_ab)  # wrong
```

**Wrong method 2.**
A point in a triangle is a weighted average of the 3 corners.
The 3 weights are positive, and their sum is 1.
So pick 3 uniform numbers, and divide them by their sum.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
corners = np.array([[0.0, 0.0], [4.0, 0.0], [1.0, 3.0]])

weights = rng.random((n, 3))
weights /= weights.sum(axis=1, keepdims=True)  # wrong
points = weights @ corners
```

![Left: points crowd at the corner C. Middle: points crowd in the center. Right: points fill the triangle evenly.](images/triangle_interior.png)

Why is method 1 wrong?
Cut the triangle halfway between AB and C, with a line parallel to AB.
The method puts half of the points in each part.
But the part near C is a small triangle, with only one quarter of the area.
So the points crowd near C.
This is the same mistake as the uniform distance in the [disk](Disk.md).

Why is method 2 wrong?
To land near the corner A, the weight of A must be much larger than the two others.
Three uniform numbers rarely do that: most of the time, they are of similar size.
So the corners are almost empty, and the center is crowded.

### The right method: fold a parallelogram

A parallelogram is a "pushed" rectangle: its opposite sides are parallel.
It is easy to fill, and a triangle is half of it.

![Left: points fill a parallelogram. Right: half of them turn around the middle and land in the triangle.](images/triangle_fold.png)

1. Take the two edges that start at A: AB and AC.
   They make a parallelogram.
2. Pick two independent uniform numbers $s$ and $t$ between 0 and 1.
   The point is:

```math
P = A + s\,(B - A) + t\,(C - A)
```

3. This fills the parallelogram evenly.
   It is a stretched and pushed square, and this multiplies every area by the same number.
4. When $s + t \le 1$, the point is in the triangle.
   Keep it.
5. When $s + t > 1$, the point is in the other half.
   Replace $s$ by $1 - s$ and $t$ by $1 - t$.

Step 5 turns the point by half a turn around the middle of the edge BC.
The other half is an exact copy of the triangle, and the turn puts one on top of the other.
A turn does not change areas, so the points stay uniform.
And we throw away nothing.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
a, b, c = np.array([[0.0, 0.0], [4.0, 0.0], [1.0, 3.0]])

s, t = rng.random((2, n, 1))
outside = s + t > 1
s = np.where(outside, 1 - s, s)
t = np.where(outside, 1 - t, t)
points = a + s * (b - a) + t * (c - a)
```

Be careful: $s$ and $t$ follow the edges of the triangle, not the x and y axes.
Each number moves the point in both x and y.

### Another right method: the square root

We can also repair wrong method 1.
Call $d$ the distance from C, as a share of the way from C to AB: 0 at C, and 1 on AB.
The part of the triangle closer to C than $d$ is a small triangle.
Its area is $d^2$ times the full area.
So, like in the [disk](Disk.md), we need a square root: $d = \sqrt{u}$.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
a, b, c = np.array([[0.0, 0.0], [4.0, 0.0], [1.0, 3.0]])

s, u = rng.random((2, n, 1))
on_ab = a + s * (b - a)
points = c + np.sqrt(u) * (on_ab - c)
```

- Good: there is no test, only one formula.
- Bad: it is harder to see why it works, and it needs a square root.

## Surface

### The common wrong method

It looks natural to give the same chance to each edge:

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
corners = np.array([[0.0, 0.0], [4.0, 0.0], [0.0, 1.0]])

edge = rng.integers(3, size=n)  # wrong: same chance for each edge
t = rng.random((n, 1))
points = (1 - t) * corners[edge] + t * corners[(edge + 1) % 3]
```

![Left: the short edge is crowded. Right: the points are spread evenly along the outline.](images/triangle_surface.png)

On the left, the short edge is crowded.
It gets one third of the points, but it is much less than one third of the outline.

### The right method

Long edges need more points.
We use the same trick as for the [rectangle](Rectangle.md).
Cut the outline at one corner and lay it flat, like a string.
Pick a uniform place on the string, then put the string back.
Each edge gets points in proportion to its length.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
# The first corner comes back at the end, to close the outline.
corners = np.array([[0.0, 0.0], [4.0, 0.0], [0.0, 1.0], [0.0, 0.0]])

lengths = np.linalg.norm(np.diff(corners, axis=0), axis=1)
corner_places = np.concatenate([[0], np.cumsum(lengths)])

place = rng.uniform(0, corner_places[-1], n)
x = np.interp(place, corner_places, corners[:, 0])
y = np.interp(place, corner_places, corners[:, 1])
points = np.column_stack([x, y])
```

## A triangle in 3D, and meshes

A triangle can also be in 3D space.
Its corners then have 3 coordinates, but it is still flat.
The package calls it `Triangle3D`:

```python
from ubiquitous_umbrella import Triangle3D

triangle = Triangle3D((0, 0, 0), (4, 0, 1), (1, 3, 2))
inside = triangle.sample_interior(1000, seed=42)
outline = triangle.sample_surface(1000, seed=42)
print(inside.shape, outline.shape)  # (1000, 3) (1000, 3)
```

The interior is the flat area of the triangle.
The surface is its outline, as in 2D.

The folding trick needs no change.
The formula $P = A + s (B - A) + t (C - A)$ works with any number of coordinates.

This is useful for **meshes**.
A mesh is a surface made of many triangles.
Most 3D models in games, films and 3D printing are meshes.
A mesh has two tables: the corners, and the 3 corner numbers of each triangle.

It looks natural to give the same chance to each triangle of the mesh.
This is wrong, because meshes often have small triangles in some places and large ones in others:

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
# A pyramid with a square base.
corners = np.array(
    [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0], [0.0, 2.0, 0.0], [1.0, 1.0, 3.0]]
)
triangles = np.array([[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4], [0, 1, 2], [0, 2, 3]])

pick = rng.integers(len(triangles), size=n)  # wrong: same chance for each triangle
a, b, c = corners[triangles[pick]].transpose(1, 0, 2)
s, t = rng.random((2, n, 1))
outside = s + t > 1
s, t = np.where(outside, 1 - s, s), np.where(outside, 1 - t, t)
points = a + s * (b - a) + t * (c - a)
```

The right method picks each triangle by its area, then a point in this triangle.
In 3D, the area is half the length of the cross product of two edges.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
# A pyramid with a square base.
corners = np.array(
    [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0], [0.0, 2.0, 0.0], [1.0, 1.0, 3.0]]
)
triangles = np.array([[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4], [0, 1, 2], [0, 2, 3]])

a, b, c = corners[triangles].transpose(1, 0, 2)
areas = np.linalg.norm(np.cross(b - a, c - a), axis=1) / 2
pick = rng.choice(len(triangles), size=n, p=areas / areas.sum())
a, b, c = a[pick], b[pick], c[pick]
s, t = rng.random((2, n, 1))
outside = s + t > 1
s, t = np.where(outside, 1 - s, s), np.where(outside, 1 - t, t)
points = a + s * (b - a) + t * (c - a)
```

The package does this for you: see the [mesh](Mesh.md) lesson.
It also fills the inside of a closed mesh.

## Next

- [Polygon](Polygon.md): many triangles in 2D.
- [Tetrahedron](Tetrahedron.md): the same idea in 3D, with 4 corners.

- [Disk](Disk.md): where the square root comes from.
- [Uniformity](Uniformity.md): how to check that points are uniform.
- [All lessons](../README.md#shapes-and-lessons)
