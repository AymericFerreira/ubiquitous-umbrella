# Cylinder

A cylinder is a disk with a height.
Here, its axis goes along z, and its center is at half its height.

- **Interior**: all the points inside the cylinder.
- **Surface**: the points on the curved side and on the two flat ends, like a closed can.

## With the package

```python
from ubiquitous_umbrella import Cylinder

cylinder = Cylinder(radius=1, height=3, center=(3, -7, 11))
inside = cylinder.sample_interior(1000, seed=42)
surface = cylinder.sample_surface(1000, seed=42)
print(inside.shape, surface.shape)  # (1000, 3) (1000, 3)
```

Each row is one point: x, y, then z.

## Interior

We describe a point with 3 numbers: its distance $r$ from the axis, its angle around the axis, and its height.

### The common wrong method

It looks natural to pick the 3 numbers uniformly:

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius, height = 2.5, 1.5
center = np.array([3.0, -7.0, 11.0])

r = radius * rng.random(n)  # wrong
angle = rng.uniform(0, 2 * np.pi, n)
z = rng.uniform(-height / 2, height / 2, n)
points = center + np.column_stack([r * np.cos(angle), r * np.sin(angle), z])
```

![Left: points crowd along the axis. Right: points fill the cylinder evenly.](images/cylinder_interior.png)

The picture shows the cylinder from above.
On the left, too many points are near the axis.

Why?
Half of the points are closer to the axis than $R/2$.
But this inner cylinder has only one quarter of the volume.
It is the same mistake as in the [disk](Disk.md).

### The right method

A cylinder is a stack of equal disks.

1. All the disks are the same, so the height is uniform.
2. In each disk, we need a uniform point.
   The [disk](Disk.md) lesson shows that this needs a square root: $r = R \sqrt{u}$, where $u$ is a uniform number between 0 and 1.
3. The angle is uniform.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius, height = 2.5, 1.5
center = np.array([3.0, -7.0, 11.0])

r = radius * np.sqrt(rng.random(n))
angle = rng.uniform(0, 2 * np.pi, n)
z = rng.uniform(-height / 2, height / 2, n)
points = center + np.column_stack([r * np.cos(angle), r * np.sin(angle), z])
```

Why a square root and not a cube root, as in the [ball](Sphere.md)?
When $r$ grows, the cylinder gets wider in 2 directions only, and its height does not change.
So the volume grows like $r^2$, not like $r^3$.

## Surface

### Two common wrong methods

**Wrong method 1.**
Put points on the curved side, and forget the two ends.
This gives a tube, not a closed cylinder.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius, height = 1.0, 3.0
center = np.array([3.0, -7.0, 11.0])

angle = rng.uniform(0, 2 * np.pi, n)
z = rng.uniform(-height / 2, height / 2, n)
x, y = radius * np.cos(angle), radius * np.sin(angle)
points = center + np.column_stack([x, y, z])  # wrong: nothing on the ends
```

**Wrong method 2.**
Give the same chance to the 3 parts: the side, the bottom and the top.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius, height = 1.0, 3.0
center = np.array([3.0, -7.0, 11.0])

part = rng.integers(3, size=n)  # wrong: same chance for each part
angle = rng.uniform(0, 2 * np.pi, n)
on_side = part == 0
r = np.where(on_side, radius, radius * np.sqrt(rng.random(n)))
z = np.where(on_side, rng.uniform(-height / 2, height / 2, n), (part - 1.5) * height)
points = center + np.column_stack([r * np.cos(angle), r * np.sin(angle), z])
```

![Left: the top is empty. Middle: the top is crowded. Right: all the parts are filled evenly.](images/cylinder_surface.png)

In the middle picture, the top is crowded.
The 3 parts get the same number of points, but they do not have the same area.

All 3 cylinders look denser near their left and right edges.
This is only an effect of the view: there, we see the side almost from its edge.

### The right method

Each part must get points in proportion to its area.

1. Cut the side from top to bottom and unroll it, like the label of a can.
   It is a rectangle.
   Its width is the length of the circle, $2 \pi R$.
   Its height is $h$.
   So its area is $2 \pi R h$.
2. The two ends are disks.
   Together, their area is $2 \pi R^2$.
3. So a point is on the side with this probability:

```math
\frac{2 \pi R h}{2 \pi R h + 2 \pi R^2} = \frac{h}{h + R}
```

4. On the side, the angle and the height are uniform, because the side is an unrolled rectangle.
5. On an end, we need a uniform point in a disk.
   So we use the square root again.
   The bottom and the top each get half of these points.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius, height = 1.0, 3.0
center = np.array([3.0, -7.0, 11.0])

on_side = rng.random(n) < height / (height + radius)
angle = rng.uniform(0, 2 * np.pi, n)
level = rng.uniform(-height / 2, height / 2, n)
r = np.where(on_side, radius, radius * np.sqrt(rng.random(n)))
z = np.where(on_side, level, np.copysign(height / 2, level))
points = center + np.column_stack([r * np.cos(angle), r * np.sin(angle), z])
```

`np.copysign(height / 2, level)` returns `height / 2` with the sign of `level`.
It sends half of the points to the top and half to the bottom.

## Next

- [Disk](Disk.md): where the square root comes from.
- [Sphere](Sphere.md): why the ball needs a cube root.
- [Cone](Cone.md): a cylinder with a tip.
- [Capsule](Capsule.md): a cylinder with round ends.
- [Uniformity](Uniformity.md): how to check that points are uniform.
- [All lessons](../README.md#shapes-and-lessons)
