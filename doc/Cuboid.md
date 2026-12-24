# Cuboid

A cuboid is a box.
A cube is a cuboid with 3 equal sizes, so this lesson covers it too.

- **Interior**: all the points inside the box.
- **Surface**: the points on its 6 faces.

## With the package

```python
from ubiquitous_umbrella import Cuboid

cuboid = Cuboid(size=(4, 2, 0.6), center=(3, -7, 11))
inside = cuboid.sample_interior(1000, seed=42)
surface = cuboid.sample_surface(1000, seed=42)
print(inside.shape, surface.shape)  # (1000, 3) (1000, 3)
```

Each row is one point: x, y, then z.

## Interior

The interior has no trap in its formula.
Pick $x$, $y$ and $z$ uniformly.
The 3 numbers must be independent.
Do not use the same seed 3 times: the [rectangle](Rectangle.md) lesson shows what goes wrong.

1. Pick 3 independent uniform numbers between -0.5 and 0.5.
   This is a point in a cube with sides of 1, around zero.
2. Multiply by the size.
   This stretches the cube into the box.
3. Add the center.

Stretching is safe.
It multiplies every volume by the same number, so equal volumes stay equal.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
size = np.array([4.0, 2.0, 0.6])
center = np.array([3.0, -7.0, 11.0])

points = center + size * rng.uniform(-0.5, 0.5, (n, 3))
```

## Surface

### The common wrong method

It looks natural to roll a die: pick one of the 6 faces, each with the same chance.
Then pick a uniform place on this face.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
size = np.array([4.0, 2.0, 0.6])
center = np.array([3.0, -7.0, 11.0])

axis = rng.integers(3, size=n)  # wrong: same chance for each pair of faces
unit = rng.uniform(-0.5, 0.5, (n, 3))
rows = np.arange(n)
unit[rows, axis] = np.copysign(0.5, unit[rows, axis])
points = center + size * unit
```

![Left: the small faces are crowded. Right: all the faces are filled evenly.](images/cuboid_surface.png)

On the left, the small face at the end of the box is crowded, and the large top face is not.

Why?
Each face gets one sixth of the points.
But here the top face has an area of 8, and the small end face has an area of 1.2.
The same number of points on a larger face means more space between them.
This method is right only for a cube, where all the faces are equal.

### The right method

A face must get points in proportion to its area.

1. Opposite faces are equal, so there are only 3 different areas.
   For sizes $a$, $b$ and $c$ along x, y and z:
   - the two faces across x have the area $bc$ each,
   - the two faces across y have the area $ac$ each,
   - the two faces across z have the area $ab$ each.
2. Pick one of the 3 axes.
   The chance of each axis is its area, divided by the sum $bc + ac + ab$.
3. Pick a point inside the box.
4. Push the point to a face along the chosen axis.
   It goes to the face on its own side: a positive number goes to 0.5, a negative number goes to -0.5.

Step 4 picks each of the two opposite faces half of the time.
The two other numbers do not change, so the point is uniform on its face.

`np.copysign(0.5, v)` returns 0.5 with the sign of `v`.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
size = np.array([4.0, 2.0, 0.6])
center = np.array([3.0, -7.0, 11.0])

areas = np.array([size[1] * size[2], size[0] * size[2], size[0] * size[1]])
axis = rng.choice(3, size=n, p=areas / areas.sum())
unit = rng.uniform(-0.5, 0.5, (n, 3))
rows = np.arange(n)
unit[rows, axis] = np.copysign(0.5, unit[rows, axis])
points = center + size * unit
```

Be careful: do not push every point to its nearest face.
The number of points on each face would then not follow its area.

## Next

- [Rectangle](Rectangle.md): the same idea in 2D.
- [Cylinder](Cylinder.md): a surface with a curved part and two flat parts.
- [Uniformity](Uniformity.md): how to check that points are uniform.
- [All lessons](../README.md#shapes-and-lessons)
