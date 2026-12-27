# Capsule

A capsule is a cylinder with a half ball on each end, like a pill.
Here, its axis goes along z.

- **Interior**: all the points inside the capsule.
- **Surface**: the points on the side of the cylinder and on the two round ends.

Read the [cylinder](Cylinder.md) and the [sphere](Sphere.md) lessons first: this lesson puts them together.

## With the package

```python
from ubiquitous_umbrella import Capsule

capsule = Capsule(radius=1.5, height=2.5, center=(3, -7, 11))
inside = capsule.sample_interior(1000, seed=42)
surface = capsule.sample_surface(1000, seed=42)
print(inside.shape, surface.shape)  # (1000, 3) (1000, 3)
```

Each row is one point: x, y, then z.
The height $h$ is the length of the cylinder part only.
The total length is $h + 2R$.

## Two parts, two different shares

The two half balls make one full ball.
So a capsule has two parts: a cylinder and a ball that is cut in two.

For each point, we first pick the part.
The chance of a part must follow its size.
But "size" does not mean the same thing for the interior and for the surface:

| | Cylinder part | Two half balls | Share of the cylinder part |
| --- | --- | --- | --- |
| Interior: volume | $\pi R^2 h$ | $\frac{4}{3} \pi R^3$ | $h / (h + \frac{4}{3} R)$ |
| Surface: area | $2 \pi R h$ | $4 \pi R^2$ | $h / (h + 2 R)$ |

The two shares are never equal.
For $R = 1.5$ and $h = 2.5$, the cylinder part has 56% of the volume, but only 45% of the surface.

## Interior

### The common wrong method

You compute one share, and use it for both the interior and the surface.
Here, the share of the surface is used for the interior:

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius, height = 1.5, 2.5
center = np.array([3.0, -7.0, 11.0])

in_cylinder = rng.random(n) < height / (height + 2 * radius)  # wrong: this is for areas
u = rng.random(n)
r = radius * np.where(in_cylinder, np.sqrt(u), np.cbrt(u))
angle = rng.uniform(0, 2 * np.pi, n)
level = rng.uniform(-1, 1, n)
ring = np.where(in_cylinder, r, r * np.sqrt(1 - level**2))
end = np.copysign(height / 2, level)
z = np.where(in_cylinder, height / 2 * level, end + r * level)
points = center + np.column_stack([ring * np.cos(angle), ring * np.sin(angle), z])
```

![Left: the two round ends are too crowded. Right: the points fill the capsule evenly.](images/capsule_interior.png)

The top row shows the points in a thin slice through the axis.
The bars show how crowded each part is: the number of points, divided by the number that its volume should get.
A fair part is at 1.

This mistake is hard to see in the top row, because each part looks uniform alone.
The bars show it: the round ends are 1.5 times more crowded than the middle.

### The right method

1. Pick the part, with the shares of the **volume**.
2. In the cylinder part, pick a uniform point as in the [cylinder](Cylinder.md) lesson.
   The distance to the axis needs a square root.
3. In the ball, pick a uniform point as in the [sphere](Sphere.md) lesson.
   The distance to the center needs a cube root.
4. Cut the ball in two.
   Move the upper half to the top of the cylinder, and the lower half to the bottom.

Moving a half ball does not change its volume, so the points stay uniform.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius, height = 1.5, 2.5
center = np.array([3.0, -7.0, 11.0])

in_cylinder = rng.random(n) < height / (height + 4 / 3 * radius)
u = rng.random(n)
r = radius * np.where(in_cylinder, np.sqrt(u), np.cbrt(u))
angle = rng.uniform(0, 2 * np.pi, n)
level = rng.uniform(-1, 1, n)
ring = np.where(in_cylinder, r, r * np.sqrt(1 - level**2))
end = np.copysign(height / 2, level)
z = np.where(in_cylinder, height / 2 * level, end + r * level)
points = center + np.column_stack([ring * np.cos(angle), ring * np.sin(angle), z])
```

`level` is a height between -1 and 1, in the cylinder or in the ball.
`np.copysign(height / 2, level)` gives the end where the half ball goes: the top for a positive level, and the bottom for a negative level.

## Surface

### The common wrong method

It looks natural to give the same chance to the 3 parts: the side and the two round ends.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius, height = 1.5, 2.5
center = np.array([3.0, -7.0, 11.0])

on_cylinder = rng.integers(3, size=n) == 0  # wrong: same chance for each part
angle = rng.uniform(0, 2 * np.pi, n)
level = rng.uniform(-1, 1, n)
ring = np.where(on_cylinder, radius, radius * np.sqrt(1 - level**2))
end = np.copysign(height / 2, level)
z = np.where(on_cylinder, height / 2 * level, end + radius * level)
points = center + np.column_stack([ring * np.cos(angle), ring * np.sin(angle), z])
```

![Left: the two round ends are crowded. Right: the points are spread evenly.](images/capsule_surface.png)

The picture shows the front half of a long capsule.
Both capsules look denser near the outline.
This is only an effect of the view: there, we see the skin almost from its edge.

On the left, the round ends are crowded.
They get two thirds of the points, but they have much less than two thirds of the area.

The shares of the volume are also wrong here.
They put too many points on the cylinder part.

### The right method

Pick the part with the shares of the **area**.
Then use a uniform angle and a uniform level.
On the round ends, a uniform level is right because of the slices of Archimedes, as in the [sphere](Sphere.md) lesson.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius, height = 1.5, 2.5
center = np.array([3.0, -7.0, 11.0])

on_cylinder = rng.random(n) < height / (height + 2 * radius)
angle = rng.uniform(0, 2 * np.pi, n)
level = rng.uniform(-1, 1, n)
ring = np.where(on_cylinder, radius, radius * np.sqrt(1 - level**2))
end = np.copysign(height / 2, level)
z = np.where(on_cylinder, height / 2 * level, end + radius * level)
points = center + np.column_stack([ring * np.cos(angle), ring * np.sin(angle), z])
```

### Another right method: one uniform height

There is a shorter way.
A slice of a sphere with the height $k$ has the area $2 \pi R k$.
A slice of the side of the cylinder with the same height has the same area, $2 \pi R k$.
So all the slices of a capsule with the same height have the same area, from one end to the other.

We only need a uniform height over the total length.
We do not pick a part.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius, height = 1.5, 2.5
center = np.array([3.0, -7.0, 11.0])

z = rng.uniform(-height / 2 - radius, height / 2 + radius, n)
in_ball = np.maximum(np.abs(z) - height / 2, 0)  # 0 on the cylinder part
ring = np.sqrt(radius**2 - in_ball**2)
angle = rng.uniform(0, 2 * np.pi, n)
points = center + np.column_stack([ring * np.cos(angle), ring * np.sin(angle), z])
```

- Good: it is short, and there are no shares to compute.
- Bad: it works for the surface only.
  In the interior, the slices with the same height do not have the same volume.

## Next

- [Cylinder](Cylinder.md) and [sphere](Sphere.md): the two parts of a capsule.
- [Cone](Cone.md): another shape with two parts.
- [Uniformity](Uniformity.md): how to check that points are uniform.
- [All lessons](../README.md#shapes-and-lessons)
