//! Uniform random points in and on geometric shapes.
//!
//! ```
//! use ubiquitous_umbrella::{Shape, Sphere};
//!
//! let sphere = Sphere::new(2.0, [0.0, 0.0, 0.0])?;
//! let inside: Vec<[f64; 3]> = sphere.sample_interior(1000, 42);
//! let on_surface = sphere.sample_surface(1000, 42);
//! # Ok::<(), ubiquitous_umbrella::ShapeError>(())
//! ```

mod capsule;
mod check;
mod cone;
mod cuboid;
mod cylinder;
mod disk;
mod ellipsoid;
mod flat;
mod hull;
mod math;
mod mesh;
mod polygon;
mod random;
mod rectangle;
mod shape;
mod solid;
mod sphere;
mod tetrahedron;
mod torus;
mod triangle;
mod triangle3d;

pub use capsule::Capsule;
pub use check::{check_points, CheckError, Part, Region, Report, Verdict, FEWEST_POINTS};
pub use cone::Cone;
pub use cuboid::Cuboid;
pub use cylinder::Cylinder;
pub use disk::Disk;
pub use ellipsoid::Ellipsoid;
pub use mesh::Mesh;
pub use polygon::Polygon;
pub use random::Uniform;
pub use rectangle::Rectangle;
pub use shape::{Shape, ShapeError, BLOCK};
pub use sphere::Sphere;
pub use tetrahedron::Tetrahedron;
pub use torus::Torus;
pub use triangle::Triangle;
pub use triangle3d::Triangle3D;
