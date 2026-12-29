# The average of a function

Often you do not want points.
You want one number: the mean temperature of a part, the mean light on a surface, the mean dose in an organ.

`average` gives you this number, and tells you how precise it is.
It chooses the points, and how many of them.

## With the package

Give it a function and a shape:

```python
import numpy as np

from ubiquitous_umbrella import Sphere, average


def heat(points):
    x, y, z = points.T
    return np.exp(z)


answer = average(heat, Sphere(), seed=42)
print(answer.evaluations)  # 256
print(abs(answer.value - 3 / np.e) < answer.error)  # True
```

The exact answer is $3/e$, which is about 1.1036.

The function gets an array with one point per row.
It returns one number for each point.
It is called only a few times, with many points at once.

The answer has these parts:

- `value`: the average.
- `error`: the error bar.
  The exact average is between `value - error` and `value + error` in about 99% of the cases.
- `evaluations`: how many points your function had to compute.
- `reached`: `True` when the error bar is as small as you asked, and there were enough points for `smallest_detail`.
- `smallest_detail`: see below.

By default, the error is at most 0.1% of the answer.
You can ask for another one, and for the surface:

```python
from ubiquitous_umbrella import Torus, average

answer = average(lambda p: p[:, 0] ** 2, Torus(), "surface", error=1e-5, seed=42)
print(answer.reached)  # True
```

### Your function works on one point only

Use a loop:

```python
from math import exp

from ubiquitous_umbrella import Disk, average


def simulate(x, y):
    return exp(-x * x - y * y)


answer = average(lambda points: [simulate(*p) for p in points], Disk(), seed=42)
print(answer.evaluations)  # 256
```

This is where `average` helps the most.
When one point takes a second, 256 points take 4 minutes.
With random points, the same precision takes days.

### The answer can be close to 0

0.1% of almost nothing is almost nothing.
So also give an error in the unit of the answer:

```python
from ubiquitous_umbrella import Sphere, average

answer = average(lambda p: p[:, 0], Sphere(), absolute_error=0.001, seed=42)
print(answer.reached)  # True
```

## What it can miss

Think of a function that is 1 everywhere, with a tiny and very high peak.
If no point is on the peak, nothing tells that there is one.
The answer is then wrong, and the error bar does not know.

No method can avoid this.
The same is true for a function that goes to infinity somewhere, such as $1/r^2$ near $r = 0$.
But you can know the size of what you can miss.
`smallest_detail` in the answer is a share of the shape.
A detail smaller than this can be missed.
With 256 points, it is about 2%.

If you know that your function can have a small detail, give its size:

```python
import numpy as np

from ubiquitous_umbrella import Sphere, average


def peak(points):
    distance = np.linalg.norm(points - [0.3, 0, 0], axis=1)
    return 1 + 1000 * (distance < 0.1)


answer = average(peak, Sphere(), error=0.05, smallest_detail=0.001, seed=42)
print(abs(answer.value - 2) < answer.error)  # True
```

The peak is a ball of radius 0.1, so it fills $0.1^3 = 0.001$ of the large ball.
There are then enough points to hit it in 99% of the cases.

## How it works

It uses two ideas.

### Copy the function

Suppose that you have a simple copy of your function, and that you know the average of this copy.
Then you only need the average of the **difference** between the two.
If the copy is good, the difference is small, and so is its error.

The copy is a polynomial.
We choose it so that it is as close as possible to the values of your function.
The average of a polynomial is easy to get: we compute it at many thousands of points.
These points are free, because they do not use your function.

There is a trap.
The polynomial was made to fit the points, so the difference at these same points is too small.
It would hide the error.
So we make 8 sets of [even points](Even.md).
For each set, the polynomial is made from the 7 **other** sets.
It never saw the points where we compute the difference.

This way, the answer is right on average even when the polynomial is a bad copy.
A bad copy only needs more points.

### Compare the answers

Each set gives its own answer.
If the 8 answers are close to each other, the error is small.

How close must they be?
The usual rule is 3.5 times the standard error, for 99%.
But this rule is for a normal distribution, and even points are different.
Most of their errors are tiny, and a few are large.
So we use 6 times the standard error.

### Do not trust the answers too much

The 8 answers can agree and still be wrong.
Think of the sharp corner of a triangle.
If no point falls there, a polynomial can go far away from your function in this corner, and nobody sees it.

But the 8 polynomials do not go away in the same direction.
So we also measure two things:

- what the polynomials leave at the points that they did not use,
- how much the polynomials differ from each other, over the whole shape.

Together, they tell how large the error would be with random points.
We add 3 times this error to the bar.

A whole part of the shape can also have no point, such as the thin side of a sheet.
The free points show this part, so we know that it is missing.
Then the polynomial does not guess there, and the bar gets larger.

The free points have an error too, and we add it as well.

We tested the bar on 12 360 runs with a known answer: smooth functions, bends and jumps, on 14 kinds of shapes and on 300 thin boxes and rectangles.
It was wrong in 9 of them.

Some functions are harder.
The worst that we found is a sharp bend on the thin sides of a sheet: the bar was wrong in 18 of 200 runs.
For a slow wave along a cone, it was wrong in 3% of the runs.
In nearly all of these runs, the answer was still as precise as we asked: only the bar was too small.
If the bar matters a lot to you, ask for a smaller error than you need.

If the error bar is too large, the number of points doubles, and all starts again.
The old points are kept.

## When it helps less

- **Jumps.**
  A polynomial cannot copy a function that jumps from 0 to 1.
  The answer is still right, but it needs many more points: 100 000 or more for 0.1%.
- **The surface of a [combined shape](Combine.md) or of a [formula](Formula.md).**
  These points are not even yet, so the average of the polynomial needs many free points.
  This can take 10 seconds, even when your function is fast.
  A very thin shape made with `-` can take 20 seconds or more.
- **Small errors.**
  The free points limit the error too.
  On the surface of a combined shape or of a formula, this limit is often near 0.1%.
  On the other shapes, it is near one part in a million, and an error close to it takes some seconds.
  Below the limit, `reached` is `False`, and more evaluations would not help.

## Next

- [Even points](Even.md): the points that it uses.
- [All lessons](../README.md#shapes-and-lessons)
