# Solids from a CAD program

CAD programs can write their parts in a STEP file (`.step` or `.stp`).
A part in such a file is a list of **faces** that close a solid.
Each face has two things:

- A **surface**: a plane, a cylinder, a cone, a sphere, a torus, or a free surface.
  It is exact: a cylinder is an axis and a radius.
- **Borders**: the edges that tell which part of the surface is used.

Read the [disk](Disk.md) lesson first: it explains rejection.
The lesson about [combining shapes](Combine.md) explains the rule "start all over".

## With the package

```python
from ubiquitous_umbrella import StepFile

file = StepFile("doc/files/plate.step")
print(file.unit)  # millimetre
print([solid.name for solid in file.solids])  # ['plate', 'pin']

plate = file.solids[0]
print(plate.sample_interior(1000, seed=42).shape)  # (1000, 3)
print(plate.sample_surface(1000, seed=42).shape)  # (1000, 3)
```

The numbers stay in the unit of the file.
The parts of an assembly come at their places, as many times as they are used.
A solid is a shape like the others, so you can also [combine](Combine.md) it.

## Surface

### A common wrong method: triangles

Most programs first turn the part into triangles, and then pick points on the triangles.
This works well for flat faces.
But a round face is then cut by flat pieces, so the points are not on it.

Here a circle becomes 16 straight sides:

```python
import numpy as np

rng = np.random.default_rng(42)
side, share = rng.integers(16, size=100_000), rng.random(100_000)
a, b = 2 * np.pi * side / 16, 2 * np.pi * (side + 1) / 16
x = (1 - share) * np.cos(a) + share * np.cos(b)
y = (1 - share) * np.sin(a) + share * np.sin(b)
print(round(1 - np.hypot(x, y).min(), 3))  # 0.019, but the points of a circle give 0
```

- Some points are 2% of the radius inside the part.
- A round hole becomes too small, and a pin becomes too thin.
- More triangles help, but each time the error is 4 times smaller, you need 2 times more sides.

### A better idea that is still wrong: uniform angles

Use the exact surface.
A torus has two angles: one around the axis, and one around the tube.
Pick both of them at random.

The points are now exactly on the surface.
But the outer side of a torus is longer than its inner side, so it needs more points:

```python
import numpy as np

rng = np.random.default_rng(42)
large, small = 2, 1
angle = rng.uniform(0, 2 * np.pi, 400_000)  # around the tube, 0 is the outer side
print(round(np.mean(np.cos(angle) > 0), 2))  # 0.5: wrong
print(round(0.5 + small / (np.pi * large), 2))  # 0.66: the share of the area
```

### The right method: angles, and a chance to be kept

A small step of the two angles makes a small piece of the surface.
Its area is not the same everywhere: here it goes with the distance to the axis.
So keep a point with the chance `area here / largest area`:

```python
import numpy as np

rng = np.random.default_rng(42)
large, small = 2, 1
angle = rng.uniform(0, 2 * np.pi, 400_000)
area = large + small * np.cos(angle)
kept = angle[rng.random(angle.size) < area / (large + small)]
print(round(np.mean(np.cos(kept) > 0), 2))  # 0.66
```

| Surface | Coordinates | Area of a small piece |
| --- | --- | --- |
| Plane | `x` and `y` | the same everywhere |
| Cylinder | angle and height | the same everywhere |
| Sphere | angle and height | the same everywhere, see the [sphere](Sphere.md) lesson |
| Cone | angle and height | goes with the distance to the axis |
| Torus | two angles | goes with the distance to the axis |

### Many faces with borders

Put a rectangle around the borders of each face, in its two coordinates.
Pick a point in the rectangle, and refuse it when it is out of the borders.

What do you do after a refused point?
It looks natural to try again in the **same** face.
This is wrong.

Take a face that is a full square, and another one with a large hole:

```python
import numpy as np

rng = np.random.default_rng(42)
n = 400_000
has_hole = rng.random(n) < 0.5  # both rectangles have the same size
x, y = rng.uniform(-0.5, 0.5, (2, n))
is_good = ~has_hole | (np.hypot(x, y) > 0.45)

true_share = 1 / (2 - np.pi * 0.45**2)
print(round(true_share, 2))  # 0.73: the share of the full square
print(round(np.mean(~has_hole), 1))  # 0.5: wrong, when you try again in the same face
print(round(np.mean(~has_hole[is_good]), 2))  # 0.73: when you start all over
```

When you stay in the face, the face with the hole gets as many points as the full one.
But it has much less area.
So pick a face by the size of its rectangle, and after a refused point **pick a face again**.

## Interior

Take a box around the solid, pick a point in it, and keep it when it is inside.
But how do you know that a point is inside?

Follow a straight line from the point, in any direction.
Count how many times it crosses a face.
From the inside, you must go out one more time than you come in, so the count is **odd**.

### When this goes wrong

The faces of a file never meet exactly.
There is a tiny gap between them, or they overlap a little.
A line that goes exactly there crosses 0 or 2 faces, and not 1.
Then the count is wrong, and a point outside looks like a point inside.

So also look at the direction of each crossing.
A good line goes in, out, in, out, in turn, and it ends outside.
If a line does not do this, forget it, and try another direction.

## How the package does it

1. It reads the exact surfaces and the edges of each face.
   It makes no triangles.
2. It checks that each solid is closed: lines from many places must go in and out in turn.
3. It cuts each face into small rectangles.
   Most of them are far from the borders, so all of their points are good.
4. It cuts the space into small boxes.
   Most of them are far from the faces, so they are full or empty.
   In the others, it follows a line from the point to the center of the box.
5. A refused point always starts all over.

The points are on the surface of the file, up to the rounding of the computer.
The borders between the faces are only as precise as the file.
Many programs write edges that are a little away from the faces, for example 0.001 mm.

## What is read

- Faces: planes, cylinders, cones, spheres and tori.
- Edges: lines, circles, ellipses and B-splines.
- Cavities, and assemblies.

These give an error, and no wrong points:

- A **free surface** (a B-spline), like the body of a car.
  This is not supported yet.
- A solid that is not closed.
- A file without solids.
  It can have only open surfaces or triangles.

Colors, notes and drawings are ignored.

The exact size of a solid is not known, so `interior_size()` gives `None`.
`interior_size_bounds()` gives two numbers, and the size is between them:

```python
import numpy as np
from ubiquitous_umbrella import StepFile

plate = StepFile("doc/files/plate.step").solids[0]
low, high = plate.interior_size_bounds()
print(low < 5 * (40 * 60 - np.pi * 12**2) < high)  # True
```

## Next

- [Mesh](Mesh.md): any solid with flat faces.
- [Combine](Combine.md): make a new shape from two shapes.
- [Uniformity](Uniformity.md): how to check that points are uniform.
- [All lessons](../README.md#shapes-and-lessons)
