//! Python API. All the math is in the `ubiquitous-umbrella` crate.

mod combine;
mod formula;
mod pool;
mod shapes;
mod step;

#[pyo3::pymodule]
mod _core {
    #[pymodule_export]
    use crate::formula::Formula;
    #[pymodule_export]
    use crate::shapes::{
        CadSolid, Capsule, Combined2D, Combined3D, Cone, Cuboid, Cylinder, Disk, Ellipsoid, Mesh,
        Polygon, Rectangle, Sphere, Tetrahedron, Torus, Triangle, Triangle3D,
    };
    #[pymodule_export]
    use crate::step::StepFile;
}
