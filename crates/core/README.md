# Ubiquitous Umbrella

Uniform random points in and on geometric shapes, in 2D and 3D.
"Uniform" means that the points are spread evenly: no part of the shape gets more points than it should.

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

- **Shapes**: disk, rectangle, triangle, polygon, sphere, cuboid, cylinder, cone, capsule, ellipsoid, torus, tetrahedron, triangle in 3D, mesh, and shapes from a formula.
- **Shapes made from other shapes**: `Combined::union`, `Combined::intersection` and `Combined::difference`.
- **A checker**: `check_points` tells if points from any source are uniform, and where they are not.
- **Seeds**: the same seed gives the same points, with any number of threads.

The project also has [packages for Python, R, MATLAB and Octave, and lessons](https://github.com/AymericFerreira/ubiquitous-umbrella) that explain the math.
