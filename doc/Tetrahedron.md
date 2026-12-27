# Tetrahedron

A tetrahedron is a pyramid with 4 corners and 4 triangular faces.
It is to 3D what the [triangle](Triangle.md) is to 2D.
We call its corners A, B, C and D.

- **Interior**: all the points inside the tetrahedron.
- **Surface**: the points on its 4 faces.

## With the package

```python
from ubiquitous_umbrella import Tetrahedron

tetrahedron = Tetrahedron((0, 0, 0), (4, 0, 0), (0, 3, 0), (0, 0, 1))
inside = tetrahedron.sample_interior(1000, seed=42)
surface = tetrahedron.sample_surface(1000, seed=42)
print(inside.shape, surface.shape)  # (1000, 3) (1000, 3)
```

Each row is one point: x, y, then z.

## Interior

A point in a tetrahedron is a weighted average of the 4 corners.
The 4 weights are positive, and their sum is 1.
We can think of them as shares: how much of A, of B, of C and of D is in the point.

### The common wrong method

It looks natural to pick 4 uniform numbers, and divide them by their sum:

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
corners = np.array([[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 1.0]])

shares = rng.random((n, 4))
shares /= shares.sum(axis=1, keepdims=True)  # wrong
points = shares @ corners
```

![Left: a tetrahedron with a gray slice. Middle: points crowd at the center of the slice. Right: points fill the slice evenly.](images/tetrahedron_interior.png)

The picture shows only the points in a thin slice of the tetrahedron.
With the wrong method, the center is crowded and the corners are almost empty.

Why?
To land near the corner A, the share of A must be much larger than the 3 others.
Four uniform numbers rarely do that.
The [triangle](Triangle.md) has the same problem with 3 numbers.

### The right method: cut a stick

Take a stick of length 1.
Cut it at 3 uniform places.
You get 4 pieces, and their sum is always 1.
The lengths of the 4 pieces are the 4 shares.

![A stick with 3 cuts, called low, middle and high. The 4 pieces are the shares of A, B, C and D.](images/tetrahedron_cuts.png)

1. Pick 3 independent uniform numbers between 0 and 1.
2. Sort them: low, middle, high.
3. The shares are: low, middle - low, high - middle, and 1 - high.
4. The point is the average of the 4 corners with these shares.

Why is it uniform?

- The 3 numbers, before the sort, are a uniform point in a cube.
- There are 6 ways to order 3 numbers.
  They cut the cube into 6 equal parts, and each part is a tetrahedron.
  In one part x < y < z, in the next one x < z < y, and so on.
- The sort moves each point to the part where the numbers go up.
  It only swaps coordinates, so it works like a mirror.
  A mirror does not change volumes.
- So the 6 parts land on top of each other, and the points stay uniform.
  This is the folding trick of the [triangle](Triangle.md), with 6 parts and not 2.
- Step 4 stretches and pushes this part into our tetrahedron.
  It multiplies every volume by the same number, so equal volumes stay equal.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
corners = np.array([[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 1.0]])

cuts = np.sort(rng.random((n, 3)), axis=1)
shares = np.diff(cuts, axis=1, prepend=0, append=1)
points = shares @ corners
```

`np.diff` gives the gaps between the cuts.
`prepend=0` and `append=1` add the two ends of the stick.

### Another right method: exponential numbers

We can repair the wrong method with one change.
Use exponential numbers in place of uniform numbers.
An exponential number is $-\ln(u)$, where $u$ is a uniform number between 0 and 1.
It is often small and sometimes large, so one share can be much larger than the others.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
corners = np.array([[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 1.0]])

shares = rng.exponential(size=(n, 4))
shares /= shares.sum(axis=1, keepdims=True)
points = shares @ corners
```

Why does it work?
The probability of 4 exponential numbers $a$, $b$, $c$ and $d$ is proportional to this:

```math
e^{-a} \times e^{-b} \times e^{-c} \times e^{-d} = e^{-(a + b + c + d)}
```

It depends only on the sum.
So for a given sum, all the ways to share it are equally likely.

- Good: there is no sort, and it works in any number of dimensions.
- Bad: it needs 4 random numbers for each point and not 3, and it needs logarithms.

## Surface

### The common wrong method

It looks natural to give the same chance to each face:

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
corners = np.array([[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 1.0]])
faces = np.array([[1, 2, 3], [0, 2, 3], [0, 1, 3], [0, 1, 2]])

pick = rng.integers(4, size=n)  # wrong: same chance for each face
a, b, c = corners[faces[pick]].transpose(1, 0, 2)
s, t = rng.random((2, n, 1))
outside = s + t > 1
s, t = np.where(outside, 1 - s, s), np.where(outside, 1 - t, t)
points = a + s * (b - a) + t * (c - a)
```

![Left: the two small faces are crowded. Right: all the faces are filled evenly.](images/tetrahedron_surface.png)

In this picture, we cut the tetrahedron open and lay its 4 faces flat.
The corner D is there 3 times, because 3 faces meet there.
On the left, the two small faces are crowded.
All the faces get the same number of points, but they do not have the same area.

### The right method

A face must get points in proportion to its area.

1. Compute the area of each face.
   In 3D, the area of a triangle is half the length of the cross product of two edges.
2. Pick a face.
   The chance of each face is its area, divided by the total area.
3. Pick a uniform point in this face, with the folding trick of the [triangle](Triangle.md) lesson.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
corners = np.array([[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 1.0]])
faces = np.array([[1, 2, 3], [0, 2, 3], [0, 1, 3], [0, 1, 2]])

a, b, c = corners[faces].transpose(1, 0, 2)
areas = np.linalg.norm(np.cross(b - a, c - a), axis=1) / 2
pick = rng.choice(4, size=n, p=areas / areas.sum())
a, b, c = a[pick], b[pick], c[pick]
s, t = rng.random((2, n, 1))
outside = s + t > 1
s, t = np.where(outside, 1 - s, s), np.where(outside, 1 - t, t)
points = a + s * (b - a) + t * (c - a)
```

The same code works for any surface made of triangles.
The [triangle](Triangle.md#a-triangle-in-3d-and-meshes) lesson says more about this.

## Next

- [Triangle](Triangle.md): the same ideas in 2D.
- [Cone](Cone.md): another shape with a tip.
- [Uniformity](Uniformity.md): how to check that points are uniform.
- [All lessons](../README.md#shapes-and-lessons)
