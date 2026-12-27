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
  The next section has an option for this.

### Your mesh is damaged, or its parts overlap

`Mesh` never repairs anything in silence.
You must ask for it, with one or more of these options.

```python
from ubiquitous_umbrella import Mesh

# A box. The last face has its own copy of 4 corners, and they are a little too far.
corners = [(x, y, z) for z in (0, 1) for y in (0, 1) for x in (0, 1)]
corners += [(1.000001, 0, 0), (1.000001, 1, 0), (1.000001, 1, 1), (1.000001, 0, 1)]
faces = [(0, 2, 3, 1), (4, 5, 7, 6), (0, 1, 5, 4), (2, 6, 7, 3), (0, 4, 6, 2), (8, 9, 10, 11)]
box = Mesh(corners, faces, join_corners=0.0001)
print(box.sample_interior(1000, seed=42).shape)  # (1000, 3)

# The last face is missing.
box = Mesh(corners, faces[:5], close_holes=True)
print(box.sample_interior(1000, seed=42).shape)  # (1000, 3)

# A second box covers a part of the first one.
corners = corners[:8] + [(x + 0.5, y, z) for x, y, z in corners[:8]]
faces = faces[:5] + [(1, 3, 7, 5)]
faces += [tuple(i + 8 for i in face) for face in faces]
both = Mesh(corners, faces, fill_overlaps=True)
print(both.sample_interior(1000, seed=42).shape)  # (1000, 3)
```

**`join_corners=distance`** closes cracks.

- Corners that are not farther apart than the distance become one corner.
  The one with the lowest number stays at its place.
- All the corners of a group must be this close to each other.
  If A is close to B, and B is close to C, but A is too far from C, you get an error.
- A corner that is this close to an open edge is put into this edge.
  This closes a crack between one long edge and several short ones.
- If a part of the mesh is thinner than the distance, its two sides become the same face.
  This is an error.
- Use a distance much smaller than the smallest detail of your mesh.

**`close_holes=True`** adds faces where some are missing.
**This is a guess.**
Nothing in the mesh tells what was there.

- The rule is: follow the open edges until you come back to a corner.
  These edges are one hole.
- The package looks at the hole from its front, and cuts it into triangles between its own corners.
- It adds no corner.
  So a hole in a ball gets a lid that is almost flat, and the volume is a little too small.
- The new faces are a part of the surface too.
- If the outline of the hole crosses itself when seen from its front, you get an error.

**`fill_overlaps=True`** makes the solid **all that any part covers**.

- The surface is then only the outside.
  Faces inside another part get no points.
  Faces that lie on each other count once.
- Here the direction of the faces matters.
  The corners of a face must turn counterclockwise, seen from outside.
- A part inside another one is a cavity when its faces point the other way, toward the cavity.
  When they point outward, it is only more material at the same place, and it changes nothing.
- When the faces of a part do not agree, the package turns them.
  But if this part is inside another one, nothing tells if it is a cavity.
  Then you get an error.
- A part that is inside out and crosses another part is also an error.
- The mesh must be closed.
  You can use the three options together.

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

### A thin wall: another good idea that is wrong

A hollow ball, a pipe or a sheet of metal has a thin wall.
Rejection keeps almost nothing there.
If the wall is one millionth of the size, about one candidate in a million is good.

So why not start from the surface?
Pick a uniform point on the outer faces, and move it inward by a random part of the thickness.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 100_000
# A hollow cube from -1 to 1, with a wall of 0.5.
points = rng.uniform(-1, 1, (n, 3))
axis = rng.integers(3, size=n)
side = rng.choice([-1, 1], size=n)
points[np.arange(n), axis] = side * (1 - 0.5 * rng.random(n))  # wrong
in_corners = np.all(np.abs(points) > 0.5, axis=1)
print(in_corners.mean() > 0.2)  # True: but the 8 corners are only 1/7 of the volume
```

Why is it wrong?
Three faces meet at a corner of the cube, so the same space is reached from three sides.
It is too crowded there.
On a curved wall, there is another error: the inner side is smaller than the outer side, but it gets as many points.
With a thinner wall these errors get smaller, but they never go away.

### The right method for a thin wall: cut it into small solids

Cut the wall into small solids that do not overlap, and that fill it exactly.
Pick one by its volume, then a uniform point in it.
No point is refused, so a thinner wall is not slower.

Which small solids?
Look at the wall from the top, and cut this view into triangles.
Above each one, there is a flat bottom and a flat top.
The three vertical edges have the thicknesses `h0`, `h1` and `h2`.
Call the corners of the bottom `a0, a1, a2`, and the corners of the top `b0, b1, b2`.
Three tetrahedra fill this piece:

| Corners | Volume |
| --- | --- |
| `a0, a1, a2, b0` | area × `h0` / 3 |
| `a1, a2, b0, b1` | area × `h1` / 3 |
| `a2, b0, b1, b2` | area × `h2` / 3 |

The area is the one of the triangle in the view from the top.
So we pick a tetrahedron by its thickness.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 100_000
# One piece of a wall. It is 3 times thicker at one corner.
bottom = np.array([[0, 0, 0.2], [1, 0, 0.5], [0, 1, 0.1]])
thickness = np.array([0.001, 0.001, 0.003])
top = bottom + thickness[:, None] * [0, 0, 1]
corners = np.concatenate([bottom, top])

first = rng.choice(3, size=n, p=thickness / thickness.sum())
cuts = np.sort(rng.random((n, 3)), axis=1)  # the stick of the tetrahedron lesson
shares = np.diff(cuts, axis=1, prepend=0, append=1)
points = np.einsum("ij,ijk->ik", shares, corners[first[:, None] + np.arange(4)])

# The mean of x must be nearer to 0 than in a wall with the same thickness everywhere.
expected = (thickness.sum() + thickness[1]) / (4 * thickness.sum())
print(abs(points[:, 0].mean() - expected) < 0.005)  # True
```

### Parts that overlap: count each place once

The common mistake is to fill each part, and to put all the points together.
The space that two parts share then gets twice as many points.

The right method is easy when you have a test for each part.
Pick a part by its volume, then a uniform point in it.
If an **earlier** part also holds this point, refuse it, and start again with a new part.
Now each place belongs to one part only.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 100_000
# Two cubes with sides of 2. They share a cube with sides of 1.
low = np.array([[0, 0, 0], [1, 1, 1]])
part = rng.integers(2, size=n)  # they have the same volume
points = low[part] + 2 * rng.random((n, 3))

shared = np.all((points > 1) & (points < 2), axis=1)
print(shared.mean() > 0.12)  # True: too many, because it is 1/15 of the solid
points = points[~(shared & (part == 1))]
shared = np.all((points > 1) & (points < 2), axis=1)
print(abs(shared.mean() - 1 / 15) < 0.005)  # True
```

The surface has the same problem, and one more.
A point on a face inside another part is not on the outside at all.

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

**Thin walls.**
When fewer than half of the candidates would be inside, the package cuts the solid into exact pieces, like above.

1. It looks at the mesh from one side, and cuts this view into small rectangles with few triangles.
2. It cuts each rectangle along the edges of its triangles, and where two triangles cross each other.
3. Over each part of the view, it sorts the triangles by height, and finds the layers that are inside.
4. It cuts each layer into tetrahedra.

A wall of one millionth of the size is then about as fast as a full solid.
There are two limits:

- Coordinates have about 16 digits.
  When the mean thickness is below about 1e-13 of the size, rounding becomes too large, and you get an error.
- A mesh with a very large number of triangles on top of each other needs too many pieces.
  Then the package goes back to the boxes.
  The points are still right, but slower.

**Parts that overlap.**
With `fill_overlaps`, the package does not only count the triangles below a point.
Each triangle counts +1 or -1, for the direction it is crossed.
The point is inside when the sum is not 0.

For the surface, it computes this sum on both sides of a point.
If both sides are inside, the point is refused, and all starts again with a new triangle.
Most triangles are fully outside or fully inside another part, so they need no test.

## Next

- [Triangle](Triangle.md): how to fill the surface of a mesh.
- [Tetrahedron](Tetrahedron.md): how to fill one tetrahedron.
- [Polygon](Polygon.md): the same ideas in 2D.
- [Uniformity](Uniformity.md): how to check that points are uniform.
- [All lessons](../README.md#shapes-and-lessons)
