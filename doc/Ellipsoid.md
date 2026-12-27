# Ellipsoid

An ellipsoid is a stretched ball.
It has one radius along each axis: $a$ along x, $b$ along y and $c$ along z.
When the 3 radii are equal, it is a [sphere](Sphere.md).

- **Interior**: all the points inside the ellipsoid.
- **Surface**: the points on its skin.

Read the [sphere](Sphere.md) lesson first: this lesson uses it.

## With the package

```python
from ubiquitous_umbrella import Ellipsoid

ellipsoid = Ellipsoid(radii=(4, 2, 1), center=(3, -7, 11))
inside = ellipsoid.sample_interior(1000, seed=42)
surface = ellipsoid.sample_surface(1000, seed=42)
print(inside.shape, surface.shape)  # (1000, 3) (1000, 3)
```

Each row is one point: x, y, then z.

## Interior: stretching is right

Make uniform points in a ball of radius 1.
Then multiply x by $a$, y by $b$ and z by $c$.

Stretching multiplies every volume by the same number, $a \times b \times c$.
Two parts with the same volume still have the same volume after it.
So the points stay uniform.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radii = np.array([4.0, 2.0, 1.0])
center = np.array([3.0, -7.0, 11.0])

height = rng.uniform(-1, 1, n)
angle = rng.uniform(0, 2 * np.pi, n)
ring = np.sqrt(1 - height**2)
directions = np.column_stack([ring * np.cos(angle), ring * np.sin(angle), height])
ball = np.cbrt(rng.random((n, 1))) * directions
points = center + radii * ball
```

The ball must be uniform first.
Do not forget the cube root: the [sphere](Sphere.md) lesson explains it.

## Surface: stretching is wrong

This is the main lesson of this page.
The trick that works for the interior does not work for the surface.

### The common wrong method

It looks natural to make uniform points on a sphere, and to stretch them:

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radii = np.array([4.0, 2.0, 1.0])
center = np.array([3.0, -7.0, 11.0])

height = rng.uniform(-1, 1, n)
angle = rng.uniform(0, 2 * np.pi, n)
ring = np.sqrt(1 - height**2)
directions = np.column_stack([ring * np.cos(angle), ring * np.sin(angle), height])
points = center + radii * directions  # wrong
```

![Left: points crowd at the two ends of a long ellipsoid. Right: points are spread evenly.](images/ellipsoid_surface.png)

The top row shows the front half of a long ellipsoid, from the side.
Both ellipsoids look denser near the outline.
This is only an effect of the view: there, we see the skin almost from its edge.
The bars show how crowded each part is: the number of points, divided by the number that its area should get.
A fair part is at 1.
With the wrong method, the two ends have about 2 times too many points.

Why?
Look at a circle first, with even gaps between the points.
Then stretch it:

![Left: a circle with points at even gaps. Right: the stretched circle has small gaps at the ends and large gaps between them.](images/ellipsoid_stretch.png)

At the top and the bottom, the outline goes in the direction of the stretch.
So the gaps get much longer.
At the two ends, the outline goes across the stretch.
So the gaps barely change.

A volume has no direction, so stretching treats all volumes in the same way.
A piece of skin has a direction, so stretching does not treat all pieces in the same way.

### The area factor

We need to know how much each small piece of skin grows.
Take a point $(x, y, z)$ on the sphere of radius 1.
Stretching multiplies the area of a small piece there by this factor:

```math
f = a b c \sqrt{\frac{x^2}{a^2} + \frac{y^2}{b^2} + \frac{z^2}{c^2}}
```

Where does it come from?

1. Put a thin tile on the sphere at this point.
   Its area is $s$ and its thickness is $h$, so its volume is $s h$.
2. Stretching multiplies its volume by $a b c$.
   The new volume is $a b c \times s h$.
3. Stretching also changes its thickness.
   The new thickness is $h$ divided by the square root in the formula.
   This comes from the distance between two parallel planes: the planes that touch the bottom and the top of the tile.
4. The new area is the new volume divided by the new thickness.
   This gives $s \times f$.

Check it with a simple case.
At the end of the long axis, the point is $(1, 0, 0)$, and $f = a b c / a = b c$.
This is right: at this place, the skin is flat across x, so only the stretches along y and z change its area.

### The right method: keep points by area

A piece that grows more must get more points.
We use rejection:

1. Make a uniform point on the sphere of radius 1.
2. Compute its area factor $f$.
3. Keep the point with the probability $f$ divided by the largest possible factor.
   If not, throw it away.
4. Stretch the points that you keep.

The largest factor is at the end of the shortest axis.
With $m$ the smallest radius, the probability to keep a point is:

```math
m \sqrt{\frac{x^2}{a^2} + \frac{y^2}{b^2} + \frac{z^2}{c^2}}
```

It is never more than 1.
The product $a b c$ disappears, because it is in both factors.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radii = np.array([4.0, 2.0, 1.0])
center = np.array([3.0, -7.0, 11.0])

height = rng.uniform(-1, 1, n)
angle = rng.uniform(0, 2 * np.pi, n)
ring = np.sqrt(1 - height**2)
directions = np.column_stack([ring * np.cos(angle), ring * np.sin(angle), height])
chance = radii.min() * np.linalg.norm(directions / radii, axis=1)
keep = rng.random(n) < chance
points = center + radii * directions[keep]
```

### How many points do we keep?

The number of points that you get is random.
To get exactly `n` points, you must repeat until you have enough.
The package does this for you.

The part that we keep depends on the shape:

| Shape | Part that we keep |
| --- | --- |
| Sphere | all the points |
| Very long needle | about 79% |
| Very flat pancake | about 50% |

It never goes below 50%.
So we make less than 2 points for each point that we keep, on average.
This is a good result for rejection.

The package uses a small change of this method.
Its first points are already a bit more crowded at the places with a large factor.
So it throws away fewer points: it always keeps at least 86%.
The result has the same law.

Most other shapes in these lessons have a direct formula that throws nothing away.
For the surface of an ellipsoid, there is no simple one.

## Next

- [Sphere](Sphere.md): how to make the points that we stretch here.
- [Torus](Torus.md): another skin that is not even, but with a trick that throws nothing away.
- [Uniformity](Uniformity.md): how to check that points are uniform.
- [All lessons](../README.md#shapes-and-lessons)
