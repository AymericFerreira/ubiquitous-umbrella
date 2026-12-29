# Ubiquitous Umbrella

Ubiquitous Umbrella gives you uniform random points in and on geometric shapes, in 2D and 3D.
"Uniform" means that the points are spread evenly: no part of the shape gets more points than it should.

It is two things in one project:

- a **library**, with a core in Rust and packages for Python, R, MATLAB and Octave,
- a set of **lessons** that explain the math, the common mistakes, and how to do it yourself with NumPy.

![Left: points crowd at the center of a disk. Right: points fill the disk evenly.](doc/images/disk_interior.png)

### Where it comes from

During my research work, I had a hard time finding how to make uniform random points in and on simple and complex shapes.
With this project, I want to give an easy tool for many shapes, and the math to understand everything.

### Install

You need Python 3.10 or newer:

```bash
pip install ubiquitous-umbrella
```

To build it from source, you also need [uv](https://docs.astral.sh/uv/) and [Rust](https://rustup.rs/) 1.88 or newer:

```bash
git clone https://github.com/AymericFerreira/ubiquitous-umbrella
cd ubiquitous-umbrella
uv venv
uv pip install .
```

Then run your code with `uv run --no-project python`, or activate the environment in `.venv`.

### Use it in Python

```python
from ubiquitous_umbrella import Sphere

sphere = Sphere(radius=2, center=(0, 0, 1))
inside = sphere.sample_interior(1000, seed=42)
on_surface = sphere.sample_surface(1000, seed=42)
print(inside.shape)  # (1000, 3)
```

Each result is a NumPy array with one point per row.
Every shape has the same two functions:

- `sample_interior` gives points inside the shape.
- `sample_surface` gives points on its boundary.
  For a flat shape, this is the outline.

Only an open `Mesh` has no interior.
Then `sample_interior` raises an error that gives the reason.

A shape can also tell more about itself:

- `contains` takes an array of points, and tells which ones are inside.
- `bounds` gives the lowest and the highest corner of a box around the shape.
- `interior_size` gives the area in 2D, and the volume in 3D.
- `surface_size` gives the length of the outline in 2D, and the area in 3D.

And you can make new shapes from other shapes:

```python
from ubiquitous_umbrella import Cuboid, Cylinder

drilled = Cuboid(size=(2, 2, 1)) - Cylinder(radius=0.5, height=3)
print(drilled.sample_surface(1000, seed=42).shape)  # (1000, 3)
```

The lesson about [combining shapes](doc/Combine.md) has the details.

A shape can also come from a formula.
The formula is below 0 inside the shape, and 0 on its surface:

```python
from ubiquitous_umbrella import Formula

ball = Formula("x^2 + y^2 + z^2 - 1", low=(-2, -2, -2), high=(2, 2, 2))
print(ball.sample_surface(1000, seed=42).shape)  # (1000, 3)
```

The lesson about [formulas](doc/Formula.md) tells what you can write in them.
This one is not in the packages for R, MATLAB and Octave yet.

### The average of a function

Do you want the average of something over a shape?
`average` chooses the points for you, and tells you how precise the answer is.

```python
import numpy as np

from ubiquitous_umbrella import Sphere, average

answer = average(lambda points: np.exp(points[:, 2]), Sphere(), seed=42)
print(answer.evaluations)  # 256
print(answer.error < 0.001 * answer.value)  # True
```

A smooth function often needs only 256 points for an error below 0.1%.
With random points, it takes hundreds of thousands.
The [lesson about averages](doc/Average.md) explains how it works, and what it can miss.

If you only want points that are spread evenly, use `sample_interior(1024, even=True)`.
There is a [lesson](doc/Even.md) for this too.

### See the points

```python
from ubiquitous_umbrella import Torus, plot

plot(Torus().sample_surface(100_000))
```

`plot` opens the points in your browser, where you can turn and zoom them.
It takes any array of shape (n, 2) or (n, 3), and returns the path of the page.
The page is one file that works without internet, so you can keep it or send it.

There is also a [web page](web/README.md) that shows every shape, next to a common wrong method.

### Check your own function

```python
from ubiquitous_umbrella import Disk, check

print(check(my_function, Disk(radius=2), "interior"))
```

`check` tells you if the points of any function are uniform.
If they are not, it says how many points are in the wrong place, and where.
The [uniformity](doc/Uniformity.md#check-any-function) lesson explains how it works.

### Use it in Rust

```bash
cargo add ubiquitous-umbrella
```

```rust
use ubiquitous_umbrella::{Shape, ShapeError, Sphere};

fn main() -> Result<(), ShapeError> {
    let sphere = Sphere::new(2.0, [0.0, 0.0, 1.0])?;
    let inside: Vec<[f64; 3]> = sphere.sample_interior(1000, 42);
    let on_surface = sphere.sample_surface(1000, 42);
    println!("{} points inside, first: {:?}", inside.len(), inside[0]);
    println!("{} points on the surface", on_surface.len());
    Ok(())
}
```

In Rust, `Combined::union`, `Combined::intersection` and `Combined::difference` make new shapes.
The trait `Region` has `contains`, `bounds` and the sizes.

### Use it in R, MATLAB or Octave

The shapes have the same names as in Python.
The same seed gives the same points.
One thing is different: the faces of a `Mesh` count the vertices from 1, and not from 0.

- [Package for R](bindings/r/README.md)
- [Package for MATLAB and Octave](bindings/matlab/README.md).
  It was not tested with MATLAB yet.

### On the GPU (experimental)

[`crates/gpu`](crates/gpu) makes the points on the graphics card.
It has all the shapes except `Mesh` and `Formula`.
[`crates/viewer`](crates/viewer/README.md) shows them in a window while they are created.
Both are Rust only, and they are not part of the Python package.
They were tested on one computer only, with an NVIDIA card on Linux, and they can still change.

### Shapes and lessons

Each lesson shows a common wrong method, why it is wrong, and the right method.
If you are new to this, start with the disk.

| Shape | Dimensions | Create it in Python |
| --- | --- | --- |
| [Disk](doc/Disk.md) | 2D | `Disk(radius, center)` |
| [Rectangle](doc/Rectangle.md) | 2D | `Rectangle(size, center)` |
| [Triangle](doc/Triangle.md) | 2D | `Triangle(a, b, c)` |
| [Polygon](doc/Polygon.md) | 2D | `Polygon(vertices)` or `Polygon(vertices, holes)` |
| [Sphere](doc/Sphere.md) | 3D | `Sphere(radius, center)` |
| [Cuboid](doc/Cuboid.md) | 3D | `Cuboid(size, center)` |
| [Cylinder](doc/Cylinder.md) | 3D | `Cylinder(radius, height, center)` |
| [Cone](doc/Cone.md) | 3D | `Cone(radius, height, center)` |
| [Capsule](doc/Capsule.md) | 3D | `Capsule(radius, height, center)` |
| [Ellipsoid](doc/Ellipsoid.md) | 3D | `Ellipsoid(radii, center)` |
| [Torus](doc/Torus.md) | 3D | `Torus(major_radius, minor_radius, center)` |
| [Tetrahedron](doc/Tetrahedron.md) | 3D | `Tetrahedron(a, b, c, d)` |
| [Triangle in 3D](doc/Triangle.md#a-triangle-in-3d-and-meshes) | 3D | `Triangle3D(a, b, c)` |
| [Any convex solid](doc/Mesh.md) | 3D | `Mesh.convex_hull(points)` |
| [Any solid or surface with flat faces](doc/Mesh.md) | 3D | `Mesh(vertices, faces)` |
| [Shapes made from other shapes](doc/Combine.md) | 2D and 3D | `a \| b`, `a & b`, `a - b` |
| [Shape from a formula](doc/Formula.md) | 2D and 3D | `Formula(formula, low, high)` |

For a convex solid, the corners are enough.
A solid with inward corners, holes or cavities also needs its faces, because the corners do not tell where the faces are.
`Mesh` also has [options](doc/Mesh.md#your-mesh-is-damaged-or-its-parts-overlap) to close cracks and holes, and to fill parts that overlap.

More lessons explain [how to check that points are uniform](doc/Uniformity.md), [how to spread points evenly](doc/Even.md) and [how to compute an average](doc/Average.md).

### Seeds

A seed is a whole number, 0 or more, that fixes the random points.

- The same seed gives the same points, with any number of threads.
- Another seed gives other points.
- In Python, the seed is optional.
  Without it, you get new points each time.
- The same seed gives the same points on Windows, Mac and Linux.

### License
You can use this project under the [MIT license](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE), as you prefer.
