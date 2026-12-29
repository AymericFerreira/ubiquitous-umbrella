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

mod average;
mod batch;
mod capsule;
mod carlson;
mod check;
mod combined;
mod cone;
mod cuboid;
mod cylinder;
mod disk;
mod ellipsoid;
mod elliptic;
mod even;
mod flat;
mod formula;
mod hull;
mod math;
mod mesh;
mod outside;
mod pieces;
mod polygon;
mod random;
mod rectangle;
mod region;
mod repair;
mod shape;
mod solid;
mod sphere;
mod tetrahedron;
mod torus;
mod tree;
mod triangle;
mod triangle3d;

#[doc(hidden)]
pub use average::average_rounds;
pub use average::{average, average_many, Average, AverageError, Goal};
pub use capsule::Capsule;
pub use check::{check_points, CheckError, Density, Part, Report, Verdict, FEWEST_POINTS};
pub use combined::Combined;
pub use cone::Cone;
pub use cuboid::Cuboid;
pub use cylinder::Cylinder;
pub use disk::Disk;
pub use ellipsoid::Ellipsoid;
pub use formula::{Formula, FormulaError};
pub use mesh::Mesh;
pub use polygon::Polygon;
pub use random::Uniform;
pub use rectangle::Rectangle;
pub use region::Region;
pub use repair::MeshOptions;
pub use shape::{Shape, ShapeError, BLOCK};
pub use sphere::Sphere;
pub use tetrahedron::Tetrahedron;
pub use torus::Torus;
pub use triangle::Triangle;
pub use triangle3d::Triangle3D;
