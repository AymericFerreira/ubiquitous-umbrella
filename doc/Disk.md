# Disk

This is the best lesson to start with.
The square root that you will see here comes back in many other shapes.

- **Interior**: all the points inside the circle.
- **Surface**: the points on the circle itself.
  In 2D, "surface" means the outline of the shape.

"Uniform" means that no place is special.
Two regions with the same area get the same number of points, on average.
On an outline, two pieces with the same length get the same number of points, on average.

## With the package

```python
from ubiquitous_umbrella import Disk

disk = Disk(radius=2.5, center=(3, -7))
inside = disk.sample_interior(1000, seed=42)
outline = disk.sample_surface(1000, seed=42)
print(inside.shape, outline.shape)  # (1000, 2) (1000, 2)
```

Each row is one point: x, then y.

## Interior

We describe a point with two numbers: its distance $r$ from the center, and its angle $\theta$.
Then $x = r \cos\theta$ and $y = r \sin\theta$.

### The common wrong method

It looks natural to pick both numbers uniformly:

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius = 2.5
center = np.array([3.0, -7.0])

r = radius * rng.random(n)  # wrong
angle = rng.uniform(0, 2 * np.pi, n)
points = center + np.column_stack([r * np.cos(angle), r * np.sin(angle)])
```

![Left: points crowd at the center of the disk. Right: points fill the disk evenly.](images/disk_interior.png)

On the left, too many points are near the center.

Why?
Cut the disk into two parts: a small disk of radius $R/2$, and the ring around it.
A uniform distance puts half of the points in the small disk.
But the small disk has only one quarter of the area.
So the points are 3 times more crowded in the small disk than in the ring.

### The right method

The number of points must follow the area, not the distance.

1. The area inside the distance $r$ is $\pi r^2$.
   The full area is $\pi R^2$.
2. So a uniform point is closer than $r$ with this probability:

```math
\frac{\pi r^2}{\pi R^2} = \frac{r^2}{R^2}
```

3. Take a uniform random number $u$ between 0 and 1.
   For any value $v$ between 0 and 1, $u$ is smaller than $v$ with probability $v$.
4. So we want $u$ to play the role of $r^2 / R^2$.
   We write $u = r^2 / R^2$.
5. We solve for $r$:

```math
r = R \sqrt{u}
```

The square root moves points away from the center, just enough to fill the larger rings.
The angle stays uniform, because all directions are the same.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius = 2.5
center = np.array([3.0, -7.0])

r = radius * np.sqrt(rng.random(n))
angle = rng.uniform(0, 2 * np.pi, n)
points = center + np.column_stack([r * np.cos(angle), r * np.sin(angle)])
```

Be careful: the radius must stay outside the square root.
`np.sqrt(radius * rng.random(n))` is right only when the radius is 1.
With a radius of 4, it gives points only up to a distance of 2.

### Another right method: rejection

Rejection means: pick points in a simpler shape, and throw away the bad ones.
Here, we pick points in the square around the disk, and keep those inside the disk.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius = 2.5
center = np.array([3.0, -7.0])

offsets = rng.uniform(-radius, radius, (n, 2))
keep = (offsets**2).sum(axis=1) <= radius**2
points = center + offsets[keep]
```

- Good: it is easy to understand, and it works for almost any shape.
- Bad: it keeps only $\pi / 4$ of the points, about 79%.
  The number of points that you get is random.
  To get exactly `n` points, you must repeat until you have enough.

## Surface

### The common wrong method

You may want to pick $x$ uniformly, and then compute $y = \pm\sqrt{R^2 - x^2}$:

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius = 2.5
center = np.array([3.0, -7.0])

x = rng.uniform(-radius, radius, n)  # wrong
y = rng.choice([-1, 1], n) * np.sqrt(radius**2 - x**2)
points = center + np.column_stack([x, y])
```

![Left: few points on the left and right of the circle. Right: points all around the circle.](images/disk_surface.png)

The picture shows the first 300 points on the circle.
Each bar outside counts the points in its part of the circle, for 3000 points.
With the wrong method, the left and right parts are almost empty.

Why?
At the top, the circle is almost flat: a small step in $x$ covers a short piece of the circle.
At the left and right, the circle is almost vertical: the same step in $x$ covers a much longer piece.
Both pieces get the same number of points, so the points on the long piece are far apart.

### The right method

A piece of the circle with angle $\theta$ has the length $R\theta$.
So equal angles give equal lengths.
A uniform angle is all we need.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
radius = 2.5
center = np.array([3.0, -7.0])

angle = rng.uniform(0, 2 * np.pi, n)
points = center + radius * np.column_stack([np.cos(angle), np.sin(angle)])
```

## Next

- [Sphere](Sphere.md): the same idea in 3D, with a cube root.
- [Torus](Torus.md): a disk that turns around an axis.
- [Uniformity](Uniformity.md): how to check that points are uniform.
- [All lessons](../README.md#shapes-and-lessons)
