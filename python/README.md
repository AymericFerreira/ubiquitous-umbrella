# Ubiquitous Umbrella

Uniform random points in and on geometric shapes, in 2D and 3D.
"Uniform" means that the points are spread evenly: no part of the shape gets more points than it should.

![Left: points crowd at the center of a disk. Right: points fill the disk evenly.](https://raw.githubusercontent.com/AymericFerreira/ubiquitous-umbrella/master/doc/images/disk_interior.png)

```bash
pip install ubiquitous-umbrella
```

```python
from ubiquitous_umbrella import Sphere, plot

sphere = Sphere(radius=2, center=(0, 0, 1))
inside = sphere.sample_interior(1000, seed=42)
on_surface = sphere.sample_surface(1000, seed=42)
print(inside.shape)  # (1000, 3)

plot(on_surface)  # opens the points in your browser
```

- **14 shapes**: disk, rectangle, triangle, polygon, sphere, cuboid, cylinder, cone, capsule, ellipsoid, torus, tetrahedron, triangle in 3D, and mesh.
- **Your own shapes**: polygons with holes, convex solids from their corners, and any solid from its corners and faces.
- **Shapes made from other shapes**: `a | b`, `a & b` and `a - b`.
- **Inside and on the boundary**, for every shape.
  Only an open mesh has no inside.
- **Shapes from a formula**: `Formula("x^2 + y^2 + z^2 - 1", low, high)`.
- **A checker**: `check` tells if the points of any function are uniform, and where they are not.
- **NumPy arrays**: each result has one point per row.
- **Fast**: the core is in Rust and uses all the processor cores.
- **Seeds**: the same seed gives the same points, with any number of threads.

The project also has [lessons](https://github.com/AymericFerreira/ubiquitous-umbrella#shapes-and-lessons).
They explain the math, the common mistakes, and how to do it yourself with NumPy.

You can use it under the MIT license or the Apache License 2.0, as you prefer.
