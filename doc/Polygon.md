# Polygon

A polygon is a flat shape with straight edges, and any number of corners.
It is **convex** when no corner points inward.
A regular hexagon is convex, and a star is not.

- **Interior**: all the points inside the polygon.
- **Surface**: the points on its edges.
  In 2D, "surface" means the outline of the shape.

Read the [triangle](Triangle.md) lesson first: this lesson uses it.

## With the package

```python
from ubiquitous_umbrella import Polygon

crown = Polygon([(0, 0), (6, 0), (6, 3), (3, 0.6), (0, 3)])
inside = crown.sample_interior(1000, seed=42)
outline = crown.sample_surface(1000, seed=42)
print(inside.shape, outline.shape)  # (1000, 2) (1000, 2)
```

Give the corners in order, in either direction.
The polygon can be convex or not.
Its outline must not cross or touch itself.

A polygon can also have holes.
Give a list of holes, and the corners of each hole:

```python
from ubiquitous_umbrella import Polygon

outline = [(0, 0), (4, 0), (4, 4), (0, 4)]
frame = Polygon(outline, holes=[[(1, 1), (3, 1), (3, 3), (1, 3)]])
inside = frame.sample_interior(1000, seed=42)
edges = frame.sample_surface(1000, seed=42)
print(inside.shape, edges.shape)  # (1000, 2) (1000, 2)
```

The holes must be inside the outline.
They must not touch or overlap each other, and they must not touch the outline.
The surface is then the outline, and also the edges of the holes.

## Interior

We know how to fill a triangle.
So we cut the polygon into triangles.
For each point, we pick one triangle, and then a point in this triangle.

This is a good plan, but it has two traps.

### Two common wrong methods

**Wrong method 1.**
Give the same chance to each triangle.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
corners = np.array([[0.0, 0.0], [6.0, 0.0], [6.0, 3.0], [3.0, 0.6], [0.0, 3.0]])
triangles = np.array([[1, 2, 3], [0, 1, 3], [0, 3, 4]])

pick = rng.integers(3, size=n)  # wrong: same chance for each triangle
a, b, c = corners[triangles[pick]].transpose(1, 0, 2)
s, t = rng.random((2, n, 1))
outside = s + t > 1
s, t = np.where(outside, 1 - s, s), np.where(outside, 1 - t, t)
points = a + s * (b - a) + t * (c - a)
```

**Wrong method 2.**
Draw all the triangles from the first corner, like an open hand fan.
Here the triangles are picked by area, but the cut itself is wrong.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
corners = np.array([[0.0, 0.0], [6.0, 0.0], [6.0, 3.0], [3.0, 0.6], [0.0, 3.0]])
triangles = np.array([[0, 1, 2], [0, 2, 3], [0, 3, 4]])  # wrong for this shape

a, b, c = corners[triangles].transpose(1, 0, 2)
u, v = b - a, c - a
areas = np.abs(u[:, 0] * v[:, 1] - u[:, 1] * v[:, 0]) / 2
pick = rng.choice(len(triangles), size=n, p=areas / areas.sum())
s, t = rng.random((2, n, 1))
outside = s + t > 1
s, t = np.where(outside, 1 - s, s), np.where(outside, 1 - t, t)
points = a[pick] + s * u[pick] + t * v[pick]
```

![Left: the thin triangle is crowded. Middle: some points are outside the polygon. Right: points fill the polygon evenly.](images/polygon_interior.png)

Why is method 1 wrong?
Each triangle gets one third of the points.
But the thin triangle at the bottom has only one sixth of the area, so it is crowded.

Why is method 2 wrong?
From the corner A, we cannot see the whole polygon.
So the first triangle goes outside, and it overlaps the second one.
Some points are not in the polygon, and the overlap gets too many points.

### The right method

1. Cut the polygon into triangles that do not overlap and do not go outside.
2. Compute the area of each triangle.
3. Pick a triangle.
   The chance of each triangle is its area, divided by the total area.
4. Pick a uniform point in this triangle, with the folding trick of the [triangle](Triangle.md) lesson.

A triangle with 40% of the area gets 40% of the points.
So all the triangles are equally crowded.

This version works for any polygon, but you must give it a correct cut.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
corners = np.array([[0.0, 0.0], [6.0, 0.0], [6.0, 3.0], [3.0, 0.6], [0.0, 3.0]])
triangles = np.array([[1, 2, 3], [0, 1, 3], [0, 3, 4]])

a, b, c = corners[triangles].transpose(1, 0, 2)
u, v = b - a, c - a
areas = np.abs(u[:, 0] * v[:, 1] - u[:, 1] * v[:, 0]) / 2
pick = rng.choice(len(triangles), size=n, p=areas / areas.sum())
s, t = rng.random((2, n, 1))
outside = s + t > 1
s, t = np.where(outside, 1 - s, s), np.where(outside, 1 - t, t)
points = a[pick] + s * u[pick] + t * v[pick]
```

The line with `areas` uses the cross product.
For two edges $u$ and $v$ that start at the same corner, the area of the triangle is:

```math
\frac{|u_x v_y - u_y v_x|}{2}
```

### How to cut: a fan, for convex polygons only

In a convex polygon, each corner sees the whole shape.
So the fan of wrong method 2 is right here.
With the corners 0, 1, 2, 3, 4 and so on, the triangles are (0, 1, 2), then (0, 2, 3), then (0, 3, 4).

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
corners = np.array([[0.0, 0.0], [4.0, -1.0], [6.0, 1.0], [5.0, 3.0], [1.0, 2.5]])

a, b, c = corners[0], corners[1:-1], corners[2:]
u, v = b - a, c - a
areas = np.abs(u[:, 0] * v[:, 1] - u[:, 1] * v[:, 0]) / 2
pick = rng.choice(len(areas), size=n, p=areas / areas.sum())
s, t = rng.random((2, n, 1))
outside = s + t > 1
s, t = np.where(outside, 1 - s, s), np.where(outside, 1 - t, t)
points = a + s * u[pick] + t * v[pick]
```

### How to cut: ear clipping, for any polygon

An **ear** is a triangle made of 3 corners in a row.
It must be inside the polygon, and no other corner may be in it.

![A polygon with 5 corners. One triangle is not an ear, because another corner is inside. Then two ears are cut, and one triangle is left.](images/polygon_ears.png)

In the first drawing, A, B and C are 3 corners in a row.
But the corner D is inside their triangle, so it is not an ear.

The method is simple:

1. Find an ear.
2. Cut it off.
   The polygon now has one corner less.
3. Start again, until only one triangle is left.

It always works, because every polygon with more than 3 corners has at least two ears.
This is a known theorem, called the two ears theorem.
It needs an outline that does not cross itself.
A polygon with $n$ corners always gives $n - 2$ triangles.

The package uses this method.
A hole is first joined to the outline by a bridge: an edge that we follow to the hole, and follow back after a full turn around it.
Then there is only one outline, and the method above works.
The code is longer than the other examples, because it must handle special cases, such as 3 corners on one line.
You can read it in [polygon.rs](../crates/core/src/polygon.rs).

### Another right method: rejection, for any polygon

Pick points in the box around the polygon, and keep those inside.
No cut is needed.

How do we know that a point is inside?
Walk from the point to the right, in a straight line, and count the edges that you cross.
An odd number means inside.
An even number means outside.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
corners = np.array([[0.0, 0.0], [6.0, 0.0], [6.0, 3.0], [3.0, 0.6], [0.0, 3.0]])

candidates = rng.uniform(corners.min(axis=0), corners.max(axis=0), (n, 2))
x, y = candidates.T
inside = np.zeros(n, dtype=bool)
for (x1, y1), (x2, y2) in zip(corners, np.roll(corners, -1, axis=0)):
    if y1 != y2:  # we never cross a flat edge
        crosses = (y1 > y) != (y2 > y)
        crossing_x = x1 + (y - y1) / (y2 - y1) * (x2 - x1)
        inside ^= crosses & (x < crossing_x)
points = candidates[inside]
```

`inside ^= ...` changes the answer each time we cross an edge.

- Good: it works for any polygon, without a cut.
- Bad: the number of points that you get is random.
  Here it keeps 60%.
  For a thin polygon in a large box, it can keep almost nothing.
- Bad: it tests every edge for every point, so many corners make it slow.

## Surface

### The common wrong method

It looks natural to give the same chance to each edge:

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
corners = np.array([[0.0, 0.0], [6.0, 0.0], [6.0, 3.0], [3.0, 0.6], [0.0, 3.0]])

edge = rng.integers(5, size=n)  # wrong: same chance for each edge
t = rng.random((n, 1))
points = (1 - t) * corners[edge] + t * corners[(edge + 1) % 5]
```

The short edges are then too crowded.
The [rectangle](Rectangle.md) lesson has a picture of this mistake.

### The right method

The string of the [rectangle](Rectangle.md) lesson works for any polygon.
Cut the outline at one corner, lay it flat, pick a uniform place, and put it back.
Each edge gets points in proportion to its length.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
corners = np.array([[0.0, 0.0], [6.0, 0.0], [6.0, 3.0], [3.0, 0.6], [0.0, 3.0]])

closed = np.vstack([corners, corners[:1]])  # the first corner comes back
lengths = np.linalg.norm(np.diff(closed, axis=0), axis=1)
corner_places = np.concatenate([[0], np.cumsum(lengths)])

place = rng.uniform(0, corner_places[-1], n)
x = np.interp(place, corner_places, closed[:, 0])
y = np.interp(place, corner_places, closed[:, 1])
points = np.column_stack([x, y])
```

## Next

- [Triangle](Triangle.md): the folding trick, and meshes in 3D.
- [Tetrahedron](Tetrahedron.md): the same family of ideas in 3D.
- [Mesh](Mesh.md): solids with any number of flat faces.
- [Uniformity](Uniformity.md): how to check that points are uniform.
- [All lessons](../README.md#shapes-and-lessons)

## Source

- [Generating uniform random points in a regular n sided polygon](http://web2.uwindsor.ca/math/hlynka/Ngon.pdf), by Myron Hlynka and Deborah Loach.
  It gives another method, for regular polygons only.
