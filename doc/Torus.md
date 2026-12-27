# Torus

A torus is a ring, like a donut.
It is a tube that goes around an axis and closes on itself.
It has two radii:

- the **major radius** $R$: from the center of the ring to the middle of the tube,
- the **minor radius** $r$: the radius of the tube itself.

The minor radius must not be larger than the major radius.
If it was, the tube would run into itself.

- **Interior**: all the points inside the tube.
- **Surface**: the points on the skin of the tube.

## With the package

```python
from ubiquitous_umbrella import Torus

torus = Torus(major_radius=1.5, minor_radius=1, center=(3, -7, 11))
inside = torus.sample_interior(1000, seed=42)
surface = torus.sample_surface(1000, seed=42)
print(inside.shape, surface.shape)  # (1000, 3) (1000, 3)
```

Each row is one point: x, y, then z.
The axis of the ring goes along z.

## Surface

Two angles give a place on the skin.
One angle goes around the ring.
The other angle goes around the tube.

### The common wrong method

It looks natural to pick both angles uniformly:

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
major, minor = 1.5, 1.0
center = np.array([3.0, -7.0, 11.0])

tube = rng.uniform(0, 2 * np.pi, n)  # wrong
around = rng.uniform(0, 2 * np.pi, n)
ring = major + minor * np.cos(tube)
points = center + np.column_stack(
    [ring * np.cos(around), ring * np.sin(around), minor * np.sin(tube)]
)
```

![Left: points crowd around the hole of the torus. Right: no crowd around the hole.](images/torus_surface.png)

The picture shows the top half of the torus, from above.
On the left, the points crowd around the hole.

Both pictures look a little denser near the two circles.
This is only an effect of the view: there, we see the skin almost from its edge.

Why is it wrong?
Bend a straight tube into a ring.
The outer side gets longer, and the inner side gets shorter.
In this picture, the outer circle is 5 times longer than the inner circle.
A uniform angle around the tube gives them the same number of points.
So the points on the inner side are 5 times more crowded.

### The right method: the mirror trick

Look at one cut through the tube:

![A cut through the tube. A point at distance d on the inner side makes a short ring. Its mirror point on the outer side makes a long ring.](images/torus_mirror.png)

Take two mirror points, at the same distance $d$ from the middle line of the tube.
They can be inside the tube, as in this drawing, or on its skin.
When we turn around the axis, each point draws a ring.

- The inner point draws a short ring, of length $2 \pi (R - d)$.
- The outer point draws a long ring, of length $2 \pi (R + d)$.

Each ring must get points in proportion to its length.
The sum of the two lengths is $4 \pi R$.
So the outer point must get this share of the pair:

```math
\frac{2 \pi (R + d)}{4 \pi R} = \frac{1}{2} \left( 1 + \frac{d}{R} \right)
```

The sum does not depend on $d$.
This is the key: the pair, taken together, already gets the right number of points.
Only the share inside the pair is wrong.
So we do not throw points away.
We only choose the side again:

1. Pick a uniform angle around the tube.
   This gives $d$ and the height of the point.
2. Put the point on the outer side with the probability above.
   If not, put it on the inner side.
3. Turn it around the axis by a uniform angle.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
major, minor = 1.5, 1.0
center = np.array([3.0, -7.0, 11.0])

tube = rng.uniform(0, 2 * np.pi, n)
d = np.abs(minor * np.cos(tube))
outer = rng.random(n) < (1 + d / major) / 2
ring = np.where(outer, major + d, major - d)

around = rng.uniform(0, 2 * np.pi, n)
points = center + np.column_stack(
    [ring * np.cos(around), ring * np.sin(around), minor * np.sin(tube)]
)
```

### Another right method: rejection

Pick both angles uniformly.
Then keep each point with a probability that follows the length of its ring.
The longest ring has the radius $R + r$, so we divide by it.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
major, minor = 1.5, 1.0
center = np.array([3.0, -7.0, 11.0])

tube = rng.uniform(0, 2 * np.pi, n)
ring = major + minor * np.cos(tube)
keep = rng.random(n) < ring / (major + minor)
tube, ring = tube[keep], ring[keep]

around = rng.uniform(0, 2 * np.pi, len(ring))
points = center + np.column_stack(
    [ring * np.cos(around), ring * np.sin(around), minor * np.sin(tube)]
)
```

- Good: the idea is general.
  The [ellipsoid](Ellipsoid.md) uses it too.
- Bad: it keeps only $R / (R + r)$ of the points.
  This is 60% here, and 50% when the two radii are equal.
  The mirror trick keeps them all.

## Interior

A cut through the tube is a disk.
So we pick a uniform point in a [disk](Disk.md), with a square root.
But this is not enough.

### The common wrong method

It looks natural to turn this uniform point around the axis, and stop there:

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
major, minor = 1.5, 1.0
center = np.array([3.0, -7.0, 11.0])

r = minor * np.sqrt(rng.random(n))
tube = rng.uniform(0, 2 * np.pi, n)  # wrong
around = rng.uniform(0, 2 * np.pi, n)
ring = major + r * np.cos(tube)
points = center + np.column_stack(
    [ring * np.cos(around), ring * np.sin(around), r * np.sin(tube)]
)
```

![Left: points crowd around the hole. Right: points fill the slice evenly.](images/torus_interior.png)

The picture shows only the points in a thin flat slice, at half the height of the torus.
On the left, the points crowd around the hole.
The reason is the same: the points near the hole make short rings.

### The right method

The mirror trick works here too, without any change.
A disk is the same on both sides of its middle line, so each point has a mirror point.

1. Pick a uniform point in the disk, with a square root.
2. Choose the side again, with the same probability as before.
3. Turn it around the axis by a uniform angle.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 1000
major, minor = 1.5, 1.0
center = np.array([3.0, -7.0, 11.0])

r = minor * np.sqrt(rng.random(n))
tube = rng.uniform(0, 2 * np.pi, n)
d = np.abs(r * np.cos(tube))
outer = rng.random(n) < (1 + d / major) / 2
ring = np.where(outer, major + d, major - d)

around = rng.uniform(0, 2 * np.pi, n)
points = center + np.column_stack(
    [ring * np.cos(around), ring * np.sin(around), r * np.sin(tube)]
)
```

## Next

- [Disk](Disk.md): where the square root comes from.
- [Ellipsoid](Ellipsoid.md): another skin that is not even.
- [Uniformity](Uniformity.md): how to check that points are uniform.
- [All lessons](../README.md#shapes-and-lessons)
