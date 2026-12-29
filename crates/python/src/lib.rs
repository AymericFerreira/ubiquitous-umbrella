//! Python API. All the math is in the `ubiquitous-umbrella` crate.

mod average;
mod combine;
mod formula;
mod pool;
mod shapes;

#[pyo3::pymodule]
mod _core {
    #[pymodule_export]
    use crate::formula::Formula;
    #[pymodule_export]
    use crate::shapes::{
        Capsule, Combined2D, Combined3D, Cone, Cuboid, Cylinder, Disk, Ellipsoid, Mesh, Polygon,
        Rectangle, Sphere, Tetrahedron, Torus, Triangle, Triangle3D,
    };
}
