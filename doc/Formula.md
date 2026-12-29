# Shape from a formula

Many shapes are easy to write as a formula.
Take $f(x, y, z) = x^2 + y^2 + z^2 - 1$.
It is below 0 inside a ball, 0 on the sphere, and above 0 outside.

- **Interior**: the points where the formula is below 0.
- **Surface**: the points where the formula is 0.
  In 2D, this is the outline.

This also works for shapes that have no name, and in 2D and in 3D.

Read the [disk](Disk.md) lesson first: it explains rejection.
The lesson about [combining shapes](Combine.md) explains the rule "start all over".

## With the package

```python
from ubiquitous_umbrella import Formula

ball = Formula("x^2 + y^2 + z^2 - 1", low=(-2, -2, -2), high=(2, 2, 2))
inside = ball.sample_interior(1000, seed=42)
surface = ball.sample_surface(1000, seed=42)
print(inside.shape, surface.shape)  # (1000, 3) (1000, 3)
```

`low` and `high` are two corners of a box around the shape.
With 2 numbers in each, the shape is in 2D, and the formula has only `x` and `y`.

A formula can use:

- numbers like `2`, `0.5` and `1e-3`, and `pi`,
- `+`, `-`, `*`, `/`, and `^` with a whole number,
- `sqrt`, `abs`, `sin`, `cos`, and `min` and `max` with 2 values or more.

The angles are in radians.

`max(a, b)` keeps the common part of two shapes, and `min(a, b)` joins them.
This one is a thin curved sheet, called a gyroid, inside a ball:

```python
from ubiquitous_umbrella import Formula

ball = "x^2 + y^2 + z^2 - 1"
gyroid = "sin(6*x)*cos(6*y) + sin(6*y)*cos(6*z) + sin(6*z)*cos(6*x)"
sheet = Formula(f"max({ball}, abs({gyroid}) - 0.1)", low=(-1.1, -1.1, -1.1), high=(1.1, 1.1, 1.1))
print(sheet.sample_surface(1000, seed=42).shape)  # (1000, 3)
```

The box is a part of the shape.
When a shape goes out of the box, it is cut there, and the flat cut is a part of the surface.
So this is a closed cylinder:

```python
from ubiquitous_umbrella import Formula

cylinder = Formula("x^2 + y^2 - 1", low=(-2, -2, 0), high=(2, 2, 1))
top = cylinder.sample_surface(100_000, seed=42)[:, 2] == 1
print(round(top.mean(), 2))  # 0.25: the area of one end is a quarter of the total
```

A formula is a shape like the others, so you can also [combine](Combine.md) it.

## Interior

### The method that works: a box

Pick a uniform point in the box.
Keep it if the formula is below 0.
If not, start all over.

```python
import numpy as np

rng = np.random.default_rng(42)
points = rng.uniform(-2, 2, (100_000, 3))
x, y, z = points.T
inside = points[x**2 + y**2 + z**2 - 1 < 0]
print(round(np.mean(np.linalg.norm(inside, axis=1) < 0.5), 2))  # 0.12, like the volume: 1/8
```

- Good: it is simple, and it is exactly uniform.
- Bad: it is slow when the shape fills only a small part of the box.

### A good idea that can miss a part

To go faster, cut the box into small cells.
Look at the formula at the corners of each cell, and forget the cells where it is above 0 everywhere.
Then pick points only in the cells that are left.

This is wrong when a small part of the shape is between the corners.

```python
import numpy as np

# A disk, and a tiny disk next to it.
x, y = np.meshgrid(np.linspace(-2, 2, 101), np.linspace(-2, 2, 101))
large = x**2 + y**2 - 1
tiny = (x - 1.7) ** 2 + (y - 1.7) ** 2 - 0.01**2
print((large < 0).any(), (tiny < 0).any())  # True False
```

The grid has more than 10 000 points, and none of them is in the tiny disk.
So this disk would never get a point.
More points help, but there is always a smaller disk.

### The right way to forget a cell: bounds

Do not look at single points.
Compute the lowest and the highest value that the formula can have in the **whole** cell.

Take the cell where $x$ and $y$ both go from 0.8 to 0.9, and the formula $x^2 + y^2 - 1$.

1. $x^2$ is between 0.64 and 0.81, and $y^2$ too.
2. So $x^2 + y^2$ is between 1.28 and 1.62.
3. So the formula is between 0.28 and 0.62.
   It is above 0 everywhere, and the cell is empty.

This is a proof, and not a guess.
It is called interval arithmetic: each step works with two numbers, the lowest and the highest.

```python
import numpy as np


def square(low, high):
    ends = low**2, high**2
    return np.where((low < 0) & (high > 0), 0, np.minimum(*ends)), np.maximum(*ends)


edges = np.linspace(-2, 2, 101)
x_low, y_low = np.meshgrid(edges[:-1], edges[:-1])
x_high, y_high = np.meshgrid(edges[1:], edges[1:])
a, b = square(x_low - 1.7, x_high - 1.7), square(y_low - 1.7, y_high - 1.7)
lowest = a[0] + b[0] - 0.01**2
print((lowest < 0).sum())  # 1: this cell can have a part of the tiny disk
```

There are three cases for a cell:

- The highest value is below 0: the cell is full.
  Each point in it is good.
- The lowest value is 0 or more: the cell is empty.
  Forget it.
- It is not clear: cut the cell in two, and look again.
  At the end, keep the cells that are still not clear, and test each point in them.

Then make each point like this:

1. Pick a cell by its volume, and a uniform point in it.
2. If the formula is 0 or more there, start all over, and **pick a cell again**.

Every small piece of the cells has the same chance.
So the points are uniform, and the cells change only the speed.

## Surface

We use the ellipse $x^2 / 9 + y^2 - 1$.
It is 6 wide and 2 high.
The parts with $x$ below -2 or above 2 have 39% of its outline.

### A common wrong method: a thin layer

Pick points in the box, and keep those where the formula is almost 0.

```python
import numpy as np

rng = np.random.default_rng(42)
x, y = rng.uniform((-3.5, -1.5), (3.5, 1.5), (4_000_000, 2)).T
near = np.abs(x**2 / 9 + y**2 - 1) < 0.01  # wrong
print(round(np.mean(np.abs(x[near]) > 2), 2))  # 0.54, but these parts have 0.39 of the outline
```

![Left: a thin layer has too many points at the two ends of the ellipse. Right: the points are spread evenly.](images/formula_surface.png)

Why is it wrong?
The layer does not have the same thickness everywhere.
Where the formula changes slowly, you can go far from the surface before it reaches 0.01.
There the layer is thick, and it gets more points.

At the ends of this ellipse, the formula changes 3 times more slowly than at the top.
So the ends are 3 times too crowded.

To move the points of the layer onto the surface does not help.
They are then at the right place, but still too crowded.

### A right method: correct the layer

The **gradient** has the slope of the formula along each axis.
Its length $|\nabla f|$ tells how fast the formula changes when you go straight away from the surface.
The thickness of the layer is $0.02 / |\nabla f|$.

So keep each point of the layer with a chance that is in proportion to $|\nabla f|$.
This removes exactly the extra points.

```python
import numpy as np

rng = np.random.default_rng(42)
x, y = rng.uniform((-3.5, -1.5), (3.5, 1.5), (4_000_000, 2)).T
near = np.abs(x**2 / 9 + y**2 - 1) < 0.01
x, y = x[near], y[near]
slope = np.hypot(2 * x / 9, 2 * y)  # the length of the gradient
kept = rng.random(x.size) < slope / slope.max()
print(round(np.mean(np.abs(x[kept]) > 2), 1))  # 0.4
```

- Good: it is short, and it works for any smooth formula.
- Bad: the points are only near the surface.
- Bad: it is very slow, because almost all the points are refused.

### Another right method: random lines

Throw random lines through the box, with all directions and all places equally likely.
Keep **all** the points where a line crosses the surface.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 400_000
angle, offset = rng.uniform(0, 2 * np.pi, n), rng.uniform(-4, 4, n)
dx, dy = np.cos(angle), np.sin(angle)
x, y = -offset * dy, offset * dx
# The crossings are the solutions of a t^2 + 2 b t + c = 0.
a, b, c = dx**2 / 9 + dy**2, x * dx / 9 + y * dy, x**2 / 9 + y**2 - 1
hit = b**2 > a * c
root = np.sqrt((b**2 - a * c)[hit])
crossings = np.concatenate([x[hit] + (sign * root - b[hit]) / a[hit] * dx[hit] for sign in (-1, 1)])
print(round(np.mean(np.abs(crossings) > 2), 1))  # 0.4
```

- Good: the points are on the surface, and you do not need the gradient.
- Bad: you must find all the crossings of each line.
  If you miss some, the points are not uniform.
- Bad: the points of one line belong together, so the points are not independent.
  To keep only one crossing of each line would be wrong.

### The right method: a height above a flat side

Look at a small piece of the surface.
Often it is like a hill: above each place of the flat ground, there is exactly one height.
So pick a uniform place on the ground, and go up to the surface.

This alone is wrong, because a steep hill has more surface above the same ground.
How much more?
We go up along $y$.
A piece of the ground with the length $d$ has this length of surface above it:

```math
d \times \frac{|\nabla f|}{|\partial f / \partial y|}
```

We call this number the **steepness**.
It is 1 for a flat top, and larger for a steep side.
So keep the point with the chance `steepness / largest steepness`.

A vertical wall has no height, and its steepness is infinite.
There, use another direction: go along $x$ and not along $y$.

One quarter of the ellipse needs two pieces.
They meet where both slopes are equal, so no piece is steeper than $\sqrt 2$.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 400_000
most = np.sqrt(2)
# The pieces meet at x = 9 / sqrt(10) and y = 1 / sqrt(10).
ground = np.array([9, 1]) / np.sqrt(10)

piece = rng.choice(2, size=n, p=ground / ground.sum())
place = rng.random(n) * ground[piece]
up_y = piece == 0
x = np.where(up_y, place, 3 * np.sqrt(1 - np.minimum(place, 1) ** 2))
y = np.where(up_y, np.sqrt(1 - place**2 / 9), place)
slope_x, slope_y = 2 * x / 9, 2 * y
steepness = np.hypot(slope_x, slope_y) / np.where(up_y, slope_y, slope_x)
kept = rng.random(n) < steepness / most
print(round(np.mean(x[kept] > 2), 2))  # 0.39
```

Why is it right?

1. Let $G_i$ be the size of the ground of piece $i$, and $S_i$ its largest steepness.
   Pick a piece with a chance in proportion to $G_i \times S_i$.
   In the example, both pieces have the same $S_i$.
2. Look at a very small piece of the surface, with the size $a$ and the steepness $s$.
   Its ground has the size $a / s$, so a place lands there with the chance $a / (s \times G_i)$.
3. We keep it with the chance $s / S_i$.
4. Multiply the three:

```math
G_i S_i \times \frac{a}{s \, G_i} \times \frac{s}{S_i} = a
```

5. Everything else is gone.
   The chance is in proportion to the size $a$, and to nothing else.

After a refused point, start all over, and pick a piece again.

### How to be sure that nothing is missed

We need cells where each line crosses the surface at most once.
Bounds can prove this too.
Compute the lowest and the highest value of the **slope** along $y$, in the whole cell.
If 0 is not between them, the formula only goes up, or only goes down.
Then it can be 0 only once on each line along $y$.

If 0 is between them for each axis, cut the cell in two, and look again.

At some places this never ends, for example at the tip of a cone.
There the surface has no clear direction, also in the smallest cell.
So there must be a limit, and some tiny cells stay **unclear**.

## How the package does it

1. It reads the text of the formula once, and makes a list of simple steps.
2. It cuts the box into cells, with bounds for the values and for the slopes.
   The bounds are a little wider than needed, so they are right also with rounding.
3. For the interior, it uses the full cells and the cells that are not clear.
4. For the surface, it uses the "height" method in each cell.
   Then it cuts the cells more, until most of the points are kept.
5. Where `min`, `max` or `abs` makes an edge, a cell gets one piece for each side of the edge.
   So the edges of a cube are fine.
6. The sides of the box are a part of the surface where the formula is below 0.
7. A refused point always starts all over.

No part of the shape is missed because it is small or thin.

The points on the surface are uniform, except in the unclear cells.
The surface has no points in them.
Most formulas have no unclear cell, and you can look at them:

```python
from ubiquitous_umbrella import Formula

box = {"low": (-1, -1, -1), "high": (1, 1, 1)}
print(len(Formula("max(abs(x), abs(y), abs(z)) - 0.5", **box).unclear_cells()))  # 0
two_cones = Formula("x^2 + y^2 - z^2", **box)  # they meet at their tips
cells = two_cones.unclear_cells()
print(0 < len(cells) < 100, abs(cells).max() < 0.001)  # True True
```

The package does not know how much surface is in an unclear cell.
It counts the size of all the sides of the cell.
When this is more than 1/1000 of the whole surface, you get an error.
The size of the whole surface is an estimate, so this limit is a good check but not a proof.

The exact size of the shape is not known, so `interior_size()` gives `None`.
`interior_size_bounds()` gives two numbers, and it is proven that the size is between them.

```python
import numpy as np
from ubiquitous_umbrella import Formula

ball = Formula("x^2 + y^2 + z^2 - 1", low=(-2, -2, -2), high=(2, 2, 2))
low, high = ball.interior_size_bounds()
print(low < 4 / 3 * np.pi < high, high - low < 0.5)  # True True
```

Some formulas give an error:

- Nothing is inside the box, like with `x^2 + y^2 + z^2`.
  This is only a point.
- The shape is much too thin.
- A part of the formula is not a number somewhere in the box, like `sqrt(x)` when `x` can be below 0.
  Write `sqrt(max(x, 0))` if this is what you want.
- The surface is not clear in too many cells.
  For example, `(x^2 + y^2 + z^2 - 1)^2 - 1e-10` has two spheres that almost touch, and the formula is almost flat between them.
  Write it as `abs(x^2 + y^2 + z^2 - 1) - 1e-5`.
  This is the same shape, and it works.
- The formula has more than 1000 steps.

It takes some time to create the shape: less than a second for simple formulas, and some seconds for difficult ones.
After this, points are fast.

## Next

- [Combine](Combine.md): make a new shape from two shapes.
- [Mesh](Mesh.md): any solid with flat faces.
- [Uniformity](Uniformity.md): how to check that points are uniform.
- [All lessons](../README.md#shapes-and-lessons)
