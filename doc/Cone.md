# Cone

A cone has a round base and a tip.
Here, its axis goes along z, and its tip is at the top.
Its center is at half its height.

- **Interior**: all the points inside the cone.
- **Surface**: the points on the curved side and on the flat base.

## With the package

```python
from ubiquitous_umbrella import Cone

cone = Cone(radius=1, height=2, center=(3, -7, 11))
inside = cone.sample_interior(1000, seed=42)
surface = cone.sample_surface(1000, seed=42)
print(inside.shape, surface.shape)  # (1000, 3) (1000, 3)
```

Each row is one point: x, y, then z.
The base is at `center - height / 2`, and the tip is at `center + height / 2`.

In this lesson, $t$ is the distance from the tip along the axis, as a share of the height.
It is 0 at the tip, and 1 at the base.
At $t$, the cone is a disk of radius $t R$.

## Interior

### The common wrong method

In a [cylinder](Cylinder.md), the height is uniform.
It looks natural to do the same here, and then to pick a uniform point in the disk at this height:

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius, height = 2.5, 1.5
center = np.array([3.0, -7.0, 11.0])

t = rng.random(n)  # wrong
r = radius * t * np.sqrt(rng.random(n))
angle = rng.uniform(0, 2 * np.pi, n)
z = height * (0.5 - t)
points = center + np.column_stack([r * np.cos(angle), r * np.sin(angle), z])
```

![Left: points crowd at the tip of the cone. Right: points fill the cone evenly.](images/cone_interior.png)

The picture shows only the points in a thin slice through the axis.
On the left, the tip is very crowded.

Why?
A uniform height gives the same number of points to each disk.
But the disks near the tip are tiny.
Half of the points are in the upper half of the cone, and it has only $1/8$ of the volume.

### The right method: a cube root, then a square root

First, we find how far the point is from the tip.

1. The part of the cone above $t$ is a small cone.
   It has the same form as the full cone, but all its sizes are multiplied by $t$.
2. Three sizes are multiplied by $t$, so its volume is multiplied by $t^3$.
3. So a uniform point is above $t$ with the probability $t^3$.
4. Take a uniform number $u$ between 0 and 1, and write $u = t^3$.
   We solve for $t$:

```math
t = \sqrt[3]{u}
```

Then, we pick a uniform point in the disk at this height.
Its radius is $t R$.
The [disk](Disk.md) lesson shows that this needs a square root, with a new uniform number $v$:

```math
r = t R \sqrt{v}
```

So the two roots do two different jobs.
The cube root is for the volume, and the square root is for the area of one disk.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius, height = 2.5, 1.5
center = np.array([3.0, -7.0, 11.0])

t = np.cbrt(rng.random(n))
r = radius * t * np.sqrt(rng.random(n))
angle = rng.uniform(0, 2 * np.pi, n)
z = height * (0.5 - t)
points = center + np.column_stack([r * np.cos(angle), r * np.sin(angle), z])
```

## Surface

The surface has two parts: the side and the base.
We must choose the part, and then a place on it.
Each step has its own trap.

### Two common wrong methods

**Wrong method 1.**
Use a uniform height on the side.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius, height = 2.5, 1.5
center = np.array([3.0, -7.0, 11.0])

slant = np.hypot(radius, height)
on_side = rng.random(n) < slant / (slant + radius)
t = np.where(on_side, rng.random(n), 1)  # wrong: uniform height on the side
r = np.where(on_side, radius * t, radius * np.sqrt(rng.random(n)))
angle = rng.uniform(0, 2 * np.pi, n)
z = height * (0.5 - t)
points = center + np.column_stack([r * np.cos(angle), r * np.sin(angle), z])
```

![Left: points crowd near the tip. Right: points are spread evenly on the side.](images/cone_surface.png)

The picture shows the front half of the side.
Both cones look denser near the left and right edges.
This is only an effect of the view: there, we see the skin almost from its edge.

On the left, the tip is crowded.
The rings near the tip are short, but they get as many points as the long rings near the base.

**Wrong method 2.**
Use the height of the cone to compute the area of the side.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius, height = 2.5, 1.5
center = np.array([3.0, -7.0, 11.0])

on_side = rng.random(n) < height / (height + radius)  # wrong: not the slant length
share = np.sqrt(rng.random(n))
t = np.where(on_side, share, 1)
r = radius * share
angle = rng.uniform(0, 2 * np.pi, n)
z = height * (0.5 - t)
points = center + np.column_stack([r * np.cos(angle), r * np.sin(angle), z])
```

This mistake is hard to see in a picture.
Each part looks uniform alone, but the side gets too few points.
A test with numbers finds it: see the [uniformity](Uniformity.md) lesson.

### The right method

First, we need the area of each part.

1. The **slant length** $s$ is the distance from the tip to the edge of the base, along the side.
   The height, the radius and the slant make a right triangle, so $s = \sqrt{R^2 + h^2}$.
2. Cut the side from the tip to the base, and lay it flat.
   It is a slice of a large pie, with the radius $s$.
   Its curved edge is the edge of the base, so its length is $2 \pi R$.
3. The area of a pie slice is half of its radius multiplied by its curved edge.
   This gives $\pi R s$.
4. The base is a disk, so its area is $\pi R^2$.
5. So a point is on the side with this probability:

```math
\frac{\pi R s}{\pi R s + \pi R^2} = \frac{s}{s + R}
```

Then, we need a place on the part.

- On the side, the part above $t$ is a smaller pie slice.
  Two sizes are multiplied by $t$, so its area is multiplied by $t^2$.
  So we need a square root: $t = \sqrt{u}$.
- On the base, we need a uniform point in a disk.
  This is a square root too: $r = R \sqrt{u}$.

On the side, the distance to the axis is $t R$.
So both parts have the same formula for the distance to the axis: $R \sqrt{u}$.
Only the height is different.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius, height = 2.5, 1.5
center = np.array([3.0, -7.0, 11.0])

slant = np.hypot(radius, height)
on_side = rng.random(n) < slant / (slant + radius)
share = np.sqrt(rng.random(n))
t = np.where(on_side, share, 1)
r = radius * share
angle = rng.uniform(0, 2 * np.pi, n)
z = height * (0.5 - t)
points = center + np.column_stack([r * np.cos(angle), r * np.sin(angle), z])
```

Why a cube root inside and a square root on the side?
A volume has 3 sizes, and an area has 2 sizes.

## Next

- [Cylinder](Cylinder.md): the same shape without a tip.
- [Tetrahedron](Tetrahedron.md): a tip with flat faces.
- [Uniformity](Uniformity.md): how to check that points are uniform.
- [All lessons](../README.md#shapes-and-lessons)
