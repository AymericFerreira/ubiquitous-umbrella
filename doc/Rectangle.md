# Rectangle

A square is a rectangle with two equal sizes, so this lesson covers it too.

- **Interior**: all the points inside the rectangle.
- **Surface**: the points on its 4 sides.
  In 2D, "surface" means the outline of the shape.

## With the package

```python
from ubiquitous_umbrella import Rectangle

rectangle = Rectangle(size=(4, 1), center=(3, -7))
inside = rectangle.sample_interior(1000, seed=42)
outline = rectangle.sample_surface(1000, seed=42)
print(inside.shape, outline.shape)  # (1000, 2) (1000, 2)
```

Each row is one point: x, then y.

## Interior

This is the easiest case: pick $x$ uniformly, and pick $y$ uniformly.
No square root is needed, because every vertical strip of the same width has the same area.

### The common wrong method

The formula has no trap, but the random numbers can have one.
The two numbers must be independent: knowing $x$ must tell you nothing about $y$.
This code breaks that rule, because it uses the same seed twice:

```python
import numpy as np

n = 1000
size = np.array([4.0, 1.0])
center = np.array([3.0, -7.0])

x = np.random.default_rng(42).uniform(-0.5, 0.5, n)
y = np.random.default_rng(42).uniform(-0.5, 0.5, n)  # wrong: same numbers as x
points = center + size * np.column_stack([x, y])
```

![Left: all points are on one diagonal line. Right: points fill the rectangle.](images/rectangle_interior.png)

A seed is the start value of a random generator.
The same seed gives the same numbers again, so here $x$ and $y$ are always equal before the scaling.
All the points are on the diagonal.

### The right method

Create one generator, and use it for all the numbers.

1. Pick two independent uniform numbers between -0.5 and 0.5.
   This is a point in a square with sides of 1, around zero.
2. Multiply by the size.
   This stretches the square into the rectangle.
3. Add the center.

Stretching is safe.
It multiplies every area by the same number, so equal areas stay equal.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
size = np.array([4.0, 1.0])
center = np.array([3.0, -7.0])

points = center + size * rng.uniform(-0.5, 0.5, (n, 2))
```

## Surface

### The common wrong method

It looks natural to pick one of the 4 sides, each with the same chance, and then a place on this side:

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
size = np.array([4.0, 1.0])
center = np.array([3.0, -7.0])

corners = center + size * np.array([[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]])
side = rng.integers(4, size=n)  # wrong: same chance for each side
t = rng.random((n, 1))
points = (1 - t) * corners[side] + t * corners[(side + 1) % 4]
```

![Left: the short sides are crowded. Right: the points are spread evenly along the outline.](images/rectangle_surface.png)

On the left, the short sides are crowded.

Why?
Each side gets one quarter of the points.
But here a long side is 4 times longer than a short side.
The same number of points on a longer side means more space between them.
This method is right only for a square, where all the sides are equal.

### The right method

Long sides need more points.
A side must get points in proportion to its length.

There is a simple way to do this.
Think of the outline as a string.

1. Cut the string at one corner, and lay it flat.
   Its length is the perimeter, $2(w + h)$, where $w$ is the width and $h$ is the height.
2. Pick a uniform place on the string.
3. Put the string back around the rectangle, and see where the place lands.

A side that takes 40% of the string gets 40% of the points.

The function `np.interp` does step 3.
It knows where the corners are on the string, and it draws straight lines between them.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
size = np.array([4.0, 1.0])
center = np.array([3.0, -7.0])

# The first corner comes back at the end, to close the outline.
corners = center + size * np.array(
    [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5], [-0.5, -0.5]]
)
lengths = np.linalg.norm(np.diff(corners, axis=0), axis=1)
corner_places = np.concatenate([[0], np.cumsum(lengths)])

place = rng.uniform(0, corner_places[-1], n)
x = np.interp(place, corner_places, corners[:, 0])
y = np.interp(place, corner_places, corners[:, 1])
points = np.column_stack([x, y])
```

The package first picks a side, with a chance that follows its length.
Then it picks a uniform place on this side.
The points have the same distribution.

## Next

- [Cuboid](Cuboid.md): the same idea in 3D.
- [Triangle](Triangle.md) and [polygon](Polygon.md): the string works there too.
- [Uniformity](Uniformity.md): how to check that points are uniform.
- [All lessons](../README.md#shapes-and-lessons)
