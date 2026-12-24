# Sphere

- **Interior**: all the points inside the sphere.
  In mathematics, this full shape is called a ball.
- **Surface**: the points on the skin of the ball, all at the same distance from the center.

We start with the surface here, because the interior uses it.

## With the package

```python
from ubiquitous_umbrella import Sphere

sphere = Sphere(radius=2.5, center=(3, -7, 11))
inside = sphere.sample_interior(1000, seed=42)
surface = sphere.sample_surface(1000, seed=42)
print(inside.shape, surface.shape)  # (1000, 3) (1000, 3)
```

Each row is one point: x, y, then z.

## Surface

### The common wrong method

We can find any place on Earth with two angles.
One angle goes around the axis, like the longitude.
The other angle starts at the north pole, where it is 0.
It ends at the south pole, where it is $\pi$.
It looks natural to pick both angles uniformly:

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius = 2.5
center = np.array([3.0, -7.0, 11.0])

around = rng.uniform(0, 2 * np.pi, n)
from_pole = rng.uniform(0, np.pi, n)  # wrong
x = np.sin(from_pole) * np.cos(around)
y = np.sin(from_pole) * np.sin(around)
z = np.cos(from_pole)
points = center + radius * np.column_stack([x, y, z])
```

![Left: points crowd at the two poles. Right: no crowd at the poles.](images/sphere_surface.png)

The top row shows the front half of the sphere, from the side.
On the left, the points crowd at the two poles.

Both spheres also look denser near the circle.
This is only an effect of the view: there, we see the surface almost from its edge.
The bottom row does not have this effect.
It shows the angle around the axis and the height of each point.
We will see below that this flat map keeps areas equal.
On the left, the top and the bottom of the map are too dense.

Why?
Look at the ring of points between two close values of the angle from the pole.
Near a pole, this ring is tiny.
At the equator, it goes around the whole sphere.
But a uniform angle gives the same number of points to each ring.
For example, the parts less than 30 degrees from a pole have about 13% of the area.
They get 33% of the points.

### The right method: a uniform height

Here is a surprising fact that Archimedes found more than 2000 years ago.
Cut a sphere into slices with the same height, like a tomato.
All the slices have the same area of skin.

Here is why.
Take a very thin slice at the height $z$, with a small height $h$.

1. Its skin is a ring.
   The radius of the ring is $\rho = \sqrt{R^2 - z^2}$.
2. The skin is not vertical.
   It leans, so the strip of skin is wider than $h$.
   Its width is $h R / \rho$.
3. The area is the length of the ring multiplied by the width of the strip:

```math
2 \pi \rho \times \frac{h R}{\rho} = 2 \pi R h
```

The $\rho$ disappears.
Near a pole, the ring is shorter, but the strip leans more and is wider.
The two effects cancel exactly.
The area depends only on $h$, not on where the slice is.

So each height is as likely as any other.
A uniform height gives a uniform sphere:

1. Pick the height $z$ uniformly between $-R$ and $R$.
2. Pick the angle $\theta$ around the axis uniformly between 0 and $2\pi$.
3. The point is on a ring of radius $\rho = \sqrt{R^2 - z^2}$, so $x = \rho \cos\theta$ and $y = \rho \sin\theta$.

The code does this for a radius of 1, and then multiplies by the radius.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius = 2.5
center = np.array([3.0, -7.0, 11.0])

height = rng.uniform(-1, 1, n)
angle = rng.uniform(0, 2 * np.pi, n)
ring = np.sqrt(1 - height**2)
directions = np.column_stack([ring * np.cos(angle), ring * np.sin(angle), height])
points = center + radius * directions
```

### Another right method: normal numbers

Normal numbers, also called Gaussian numbers, follow the bell curve.
Pick 3 independent normal numbers and use them as x, y and z.
Then move the point to the sphere: divide it by its distance from zero.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius = 2.5
center = np.array([3.0, -7.0, 11.0])

directions = rng.normal(size=(n, 3))
directions /= np.linalg.norm(directions, axis=1, keepdims=True)
points = center + radius * directions
```

Why does it work?
The probability of a point $(x, y, z)$ is proportional to this:

```math
e^{-x^2/2} \times e^{-y^2/2} \times e^{-z^2/2} = e^{-(x^2 + y^2 + z^2)/2}
```

It depends only on $x^2 + y^2 + z^2$, the square of the distance from zero.
So no direction is special.

- Good: it works in any number of dimensions, with the same code.
- Bad: it needs 3 random numbers for each point, not 2.
  A normal number also costs more to make than a uniform number.

Do not do this with 3 uniform numbers between -1 and 1.
They fill a cube, and a cube has more space toward its corners.
So the directions of the corners get too many points.

## Interior

A point inside is a direction and a distance from the center.
A uniform direction is a uniform point on a sphere of radius 1.
We know how to make one now.
We still need the distance.

### The common wrong method

It looks natural to pick a uniform distance:

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius = 2.5
center = np.array([3.0, -7.0, 11.0])

height = rng.uniform(-1, 1, n)
angle = rng.uniform(0, 2 * np.pi, n)
ring = np.sqrt(1 - height**2)
directions = np.column_stack([ring * np.cos(angle), ring * np.sin(angle), height])
r = radius * rng.random((n, 1))  # wrong
points = center + r * directions
```

![Left: points crowd at the center of the ball. Right: points fill the ball evenly.](images/sphere_interior.png)

Both balls have the same number of points.
The picture shows only the points in a thin slice through the middle, like a slice of an orange.
On the left, too many points are near the center.

Why?
A uniform distance puts half of the points closer than $R/2$.
But a ball with half the radius has only $1/8$ of the volume.

### The right method: a cube root

The steps are the same as for the [disk](Disk.md), with a volume in place of an area.

1. The volume inside the distance $r$ is $\frac{4}{3} \pi r^3$.
   The full volume is $\frac{4}{3} \pi R^3$.
2. So a uniform point is closer than $r$ with the probability $r^3 / R^3$.
3. Take a uniform number $u$ between 0 and 1, and write $u = r^3 / R^3$.
4. We solve for $r$:

```math
r = R \sqrt[3]{u}
```

In 2D, the area grows like $r^2$, so we need a square root.
In 3D, the volume grows like $r^3$, so we need a cube root.
A square root is not enough here: the center would still get too many points.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius = 2.5
center = np.array([3.0, -7.0, 11.0])

height = rng.uniform(-1, 1, n)
angle = rng.uniform(0, 2 * np.pi, n)
ring = np.sqrt(1 - height**2)
directions = np.column_stack([ring * np.cos(angle), ring * np.sin(angle), height])
r = radius * np.cbrt(rng.random((n, 1)))
points = center + r * directions
```

### Another right method: rejection

Rejection means: pick points in a simpler shape, and throw away the bad ones.
Here, we pick points in the cube around the ball, and keep those inside the ball.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius = 2.5
center = np.array([3.0, -7.0, 11.0])

offsets = rng.uniform(-radius, radius, (n, 3))
keep = (offsets**2).sum(axis=1) <= radius**2
points = center + offsets[keep]
```

- Good: it is easy to understand, and it needs no root, sine or cosine.
- Bad: it keeps only $\pi / 6$ of the points, about 52%.
  The number of points that you get is random.
  To get exactly `n` points, you must repeat until you have enough.
- Bad: it gets much worse with more dimensions.
  In 10 dimensions, it keeps about 1 point in 400.

It does not work for the surface.
A random point is almost never exactly on the sphere.

## Next

- [Ellipsoid](Ellipsoid.md): what happens when you stretch a sphere.
- [Capsule](Capsule.md): a ball cut in two, with a cylinder between the halves.
- [Cylinder](Cylinder.md): a disk with a height.
- [Uniformity](Uniformity.md): how to check that points are uniform.
- [All lessons](../README.md#shapes-and-lessons)

## Source

- [Picking random points in the volume of a sphere with uniform probability](https://math.stackexchange.com/questions/87230/picking-random-points-in-the-volume-of-sphere-with-uniform-probability), on Mathematics Stack Exchange.
