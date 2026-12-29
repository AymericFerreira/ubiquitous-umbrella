# Even points

Random points make groups and gaps.
This is normal: each point ignores all the others.
But when you compute an average over a shape, the groups count too much and the gaps are forgotten.

Even points avoid both.
Each point alone is still uniform, but together they share the space.

![Left: random points in a disk, with groups and gaps. Right: even points, without them.](images/even_disk.png)

## With the package

Add `even=True`:

```python
from ubiquitous_umbrella import Torus

torus = Torus(major_radius=2, minor_radius=0.5)
points = torus.sample_interior(1024, seed=42, even=True)
print(points.shape)  # (1024, 3)
```

It works for every shape, inside and on the surface.
Only the surface of a [combined shape](Combine.md) or of a [formula](Formula.md) still gives random points.

## When to use them

Use them to compute an **average** over a shape: a mean temperature, the light on a surface, the mass of a part.

This example computes the mean of $x^2$ in a ball of radius 1.
The exact answer is 0.2.
It does this for 100 seeds, and prints the usual error.

```python
import numpy as np

from ubiquitous_umbrella import Sphere

ball = Sphere()
for even in (False, True):
    errors = [
        (ball.sample_interior(1024, seed=seed, even=even)[:, 0] ** 2).mean() - 0.2
        for seed in range(100)
    ]
    print(even, f"{np.std(errors):.5f}")
```

With random points, an error 10 times smaller needs 100 times more points.
With even points and a smooth function, about 5 to 10 times more points are enough.

How many points does it take to get an average right to 0.1%?
We tried five smooth functions on all the shapes:

| | Random points | Even points |
| --- | --- | --- |
| Basic shapes, smooth function | about 340 000 | about 500 |
| Basic shapes, function with a jump | about 560 000 | about 8 000 |
| Meshes, smooth function | about 380 000 | about 4 000 |

The gain is smaller inside a mesh that is not convex.
In a ring made of triangles, it was only 12 times.

## Three rules

1. Use a **power of 2** for the number of points: 1024, 2048, 4096.
   The points share the space best at these numbers.
2. Use **all** the points, in any order.
   One half of them, or one point out of 10, is less even.
3. To know the error, use **several seeds**.
   Each seed gives another set of even points.
   If the averages are close to each other, the error is small.

```python
import numpy as np

from ubiquitous_umbrella import Sphere

ball = Sphere()
means = [
    (ball.sample_interior(1024, seed=seed, even=True)[:, 0] ** 2).mean()
    for seed in range(16)
]
print(np.mean(means), "+/-", np.std(means, ddof=1) / np.sqrt(len(means)))
```

Be careful: if the function has a very thin peak, all the seeds can miss it.
Then the averages agree, but they are all wrong.

## When not to use them

Even points are not independent.
Do not use them when chance itself matters: to simulate atoms that fall at random, or to test a statistical method.

Take care with **pairs** of points too.
Even points stay away from each other, so short distances are too rare.
If you add something up over all the pairs, also count each point with itself.

## How it works

We start in the unit cube, with [Sobol points](https://en.wikipedia.org/wiki/Sobol_sequence).
Cut the cube into boxes of the same size, in one of many ways.
Each box gets the same number of points.

These points are always the same, and some are exactly on the border.
So we move them at random, in a way that keeps the right number in each box.
This is Owen's scrambling.
Now each point alone is exactly uniform.

Then we bend the cube into the shape.
For a [disk](Disk.md), this is the formula of the lesson: $r = R\sqrt{u}$, and a uniform angle.

But some good formulas for random points are bad here.
They must keep neighbours together:

- A [triangle](Triangle.md) must not fold its points.
  We use $\sqrt{u}$ to go from a corner to the opposite side.
- A [torus](Torus.md) must not use the mirror.
  We solve an equation for the angle around the tube.
  It is the same equation as for the orbit of a planet.
- An [ellipsoid](Ellipsoid.md) must not throw points away.
  We compute how much area is below each height.
- A [mesh](Mesh.md) must not jump between triangles that are far apart.
  We visit them along a curve that always goes to a neighbour.

## Next

- [Uniformity](Uniformity.md): how to check that points are uniform.
- [All lessons](../README.md#shapes-and-lessons)
