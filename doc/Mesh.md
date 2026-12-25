# Mesh

A mesh is a shape in 3D made of flat faces.
It has two tables: the corners, and the corner numbers of each face.
Most 3D models in games, films and 3D printing are meshes.

- **Interior**: all the points inside the solid.
- **Surface**: the points on the faces.

Read the [triangle](Triangle.md) and [tetrahedron](Tetrahedron.md) lessons first: this lesson uses them.

## With the package

### You have only the corners

```python
from ubiquitous_umbrella import Mesh

corners = [(0, 0, 0), (2, 0, 0), (2, 2, 0), (0, 2, 0), (1, 1, 3)]
pyramid = Mesh.convex_hull(corners)
inside = pyramid.sample_interior(1000, seed=42)
surface = pyramid.sample_surface(1000, seed=42)
print(inside.shape, surface.shape)  # (1000, 3) (1000, 3)
```

Give any number of corners, in any order.
The package finds the faces.
It makes the **convex hull**: the smallest solid without inward corners that holds all the points.
Think of a rubber sheet pulled tight around them.

A point inside this solid is ignored.
So if one of your corners should point inward, `convex_hull` gives another solid than the one you want.

### Your solid has inward corners, holes or cavities

Then the corners alone are not enough.
Many different solids can have the same corners, and only the faces tell which one is yours.
So give the faces too.
Each face is a list of corner numbers, counted from 0, in order around the face.

```python
from ubiquitous_umbrella import Mesh

corners = [
    (0, 0, 0), (3, 0, 0), (3, 1, 0), (1, 1, 0), (1, 2, 0), (0, 2, 0),
    (0, 0, 1), (3, 0, 1), (3, 1, 1), (1, 1, 1), (1, 2, 1), (0, 2, 1),
]
faces = [
    (0, 1, 2, 3, 4, 5), (6, 7, 8, 9, 10, 11),
    (0, 1, 7, 6), (1, 2, 8, 7), (2, 3, 9, 8), (3, 4, 10, 9), (4, 5, 11, 10), (5, 0, 6, 11),
]
l_shape = Mesh(corners, faces)
inside = l_shape.sample_interior(1000, seed=42)
print(inside.shape)  # (1000, 3)
```

The rules are:

- A face can have 3 corners or more, and it can have inward corners.
  It must be flat.
- The interior exists only when the mesh is **closed**, like a bag without an opening.
  Each edge must belong to 2 faces, or to another even number of faces.
  If the mesh is open, `sample_interior` raises an error, but `sample_surface` works.
- The direction of the faces does not matter.
- A closed surface inside another one makes a cavity.
- A face cannot have a hole.
  Cut it into several faces around the hole.
- Parts of the mesh must not overlap or cross each other.
  The package does not check this.
  The space that two parts share then counts as **outside**.

## Surface

The common mistake is to give the same chance to each triangle.
Small triangles are then crowded.
Pick each triangle by its area, then a point in it.
The [triangle](Triangle.md#a-triangle-in-3d-and-meshes) lesson has the code.

## Interior

### A good idea that is often wrong

We know how to fill a tetrahedron.
So take one corner of the mesh, and join it to every triangle.
This makes one tetrahedron for each triangle.
Pick a tetrahedron by its volume, then a point in it.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
# A solid in the shape of an L.
corners = np.array(
    [[x, y, z] for z in (0, 1) for x, y in [(0, 0), (3, 0), (3, 1), (1, 1), (1, 2), (0, 2)]],
    dtype=float,
)
ends = [[0, 1, 2], [0, 2, 3], [0, 3, 4], [0, 4, 5]]
sides = [[i, (i + 1) % 6, i + 6] for i in range(6)]
sides += [[(i + 1) % 6, (i + 1) % 6 + 6, i + 6] for i in range(6)]
triangles = np.array(ends + [[a + 6, b + 6, c + 6] for a, b, c in ends] + sides)

top = corners[1]
a, b, c = corners[triangles].transpose(1, 0, 2)
volumes = np.abs(np.einsum("ij,ij->i", a - top, np.cross(b - top, c - top))) / 6
pick = rng.choice(len(triangles), size=n, p=volumes / volumes.sum())
cuts = np.sort(rng.random((n, 3)), axis=1)  # the stick of the tetrahedron lesson
s, t, u = np.diff(cuts, axis=1, prepend=0).T[:, :, None]
points = top + s * (a[pick] - top) + t * (b[pick] - top) + u * (c[pick] - top)  # wrong
print(np.mean((points[:, 0] > 1) & (points[:, 1] > 1)) > 0.05)  # True: they are outside
```

Why is it wrong?
From the corner `top`, we cannot see all the solid.
So some tetrahedra go outside, and some overlap.
It is the same trap as the fan in the [polygon](Polygon.md) lesson.

For a **convex** solid, each corner sees everything.
Then this method is right, and very fast.
`Mesh.convex_hull` uses it.

### The right method for any closed mesh: rejection

Pick points in the box around the mesh, and keep those inside.

How do we know that a point is inside?
Walk straight down from the point, and count the triangles that you cross.
An odd number means inside.
An even number means outside.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
# The same L, with the same triangles.
corners = np.array(
    [[x, y, z] for z in (0, 1) for x, y in [(0, 0), (3, 0), (3, 1), (1, 1), (1, 2), (0, 2)]],
    dtype=float,
)
ends = [[0, 1, 2], [0, 2, 3], [0, 3, 4], [0, 4, 5]]
sides = [[i, (i + 1) % 6, i + 6] for i in range(6)]
sides += [[(i + 1) % 6, (i + 1) % 6 + 6, i + 6] for i in range(6)]
triangles = np.array(ends + [[a + 6, b + 6, c + 6] for a, b, c in ends] + sides)

candidates = rng.uniform(corners.min(axis=0), corners.max(axis=0), (n, 3))
x, y, z = candidates.T
inside = np.zeros(n, dtype=bool)
for a, b, c in corners[triangles]:
    u, v = b - a, c - a
    area = u[0] * v[1] - u[1] * v[0]  # twice the area, seen from the top
    if area != 0:  # we never cross a vertical triangle
        s = ((x - a[0]) * v[1] - (y - a[1]) * v[0]) / area
        t = (u[0] * (y - a[1]) - u[1] * (x - a[0])) / area
        height = a[2] + s * u[2] + t * v[2]
        inside ^= (s >= 0) & (t >= 0) & (s + t <= 1) & (height < z)
points = candidates[inside]
print(np.any((points[:, 0] > 1) & (points[:, 1] > 1)))  # False
```

- Good: it works for any closed mesh, also with holes through it and cavities.
- Bad: it tests every triangle for every point, so a large mesh is slow.
- Bad: for a thin solid, it keeps almost nothing.
- Bad: when the line goes exactly through an edge, rounding can count it twice or never.

### How the package does it

The package uses rejection too, but it does more work before the first point.

1. It cuts the space around the mesh into many boxes.
2. It throws away the boxes that are outside.
   In a box that is fully inside, no test is needed.
3. In the other boxes, near the surface, it tests only the few triangles in the box.
   The test is exact, also on an edge.
4. For each point, it picks a box by its volume, then a uniform point in this box.
   If the point is outside the solid, it starts again, and it also picks a **new box**.

The last rule is important.
A second try in the same box looks natural, but it is wrong.
A box that is almost empty would then get as many points as a full box of the same size.

The boxes do not have to be perfect.
They change only the speed, never the result.

A thin and curved wall is the hardest case.
Many of its boxes are almost empty, so each point needs more tries.
A solid that is much too thin gives an error.

## Next

- [Triangle](Triangle.md): how to fill the surface of a mesh.
- [Tetrahedron](Tetrahedron.md): how to fill one tetrahedron.
- [Polygon](Polygon.md): the same ideas in 2D.
- [Uniformity](Uniformity.md): how to check that points are uniform.
- [All lessons](../README.md#shapes-and-lessons)
