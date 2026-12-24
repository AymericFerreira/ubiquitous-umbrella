use numpy::{PyArray2, PyArrayMethods};
use pyo3::{
    exceptions::{PyOSError, PyValueError},
    prelude::*,
};
use ubiquitous_umbrella::{self as core, Shape};

fn value_error(error: core::ShapeError) -> PyErr {
    PyValueError::new_err(error.to_string())
}

/// Creates an (n, D) array and fills it without holding the GIL.
fn sample<'py, const D: usize>(
    py: Python<'py>,
    n: usize,
    seed: Option<u64>,
    fill: impl FnOnce(&mut [[f64; D]], u64) + Send,
) -> PyResult<Bound<'py, PyArray2<f64>>> {
    let seed = match seed {
        Some(seed) => seed,
        None => getrandom::u64().map_err(|e| PyOSError::new_err(e.to_string()))?,
    };
    // numpy.zeros raises a normal Python error when n is too large.
    let array = py
        .import("numpy")?
        .call_method1("zeros", ((n, D),))?
        .cast_into::<PyArray2<f64>>()?;
    {
        let mut points = array.readwrite();
        let (points, _) = points.as_slice_mut()?.as_chunks_mut::<D>();
        if n <= core::BLOCK {
            py.detach(|| fill(points, seed));
        } else {
            let pool = crate::pool::current()?;
            py.detach(|| pool.install(|| fill(points, seed)));
        }
    }
    Ok(array)
}

/// Defines a Python class for a shape. Only the constructor is different.
macro_rules! shape_class {
    ($(#[$doc:meta])* $name:ident { $($constructor:tt)* }) => {
        $(#[$doc])*
        #[pyclass(frozen)]
        pub struct $name(core::$name);

        #[pymethods]
        impl $name {
            $($constructor)*

            /// Return n uniform points inside the shape, one per row.
            #[pyo3(signature = (n, seed=None))]
            fn sample_interior<'py>(
                &self,
                py: Python<'py>,
                n: usize,
                seed: Option<u64>,
            ) -> PyResult<Bound<'py, PyArray2<f64>>> {
                sample(py, n, seed, |out, seed| self.0.fill_interior(out, seed))
            }

            /// Return n uniform points on the boundary, one per row.
            #[pyo3(signature = (n, seed=None))]
            fn sample_surface<'py>(
                &self,
                py: Python<'py>,
                n: usize,
                seed: Option<u64>,
            ) -> PyResult<Bound<'py, PyArray2<f64>>> {
                sample(py, n, seed, |out, seed| self.0.fill_surface(out, seed))
            }
        }
    };
}

shape_class! {
    /// A disk in 2D. Its surface is the circle.
    Disk {
        #[new]
        #[pyo3(signature = (radius=1.0, center=[0.0, 0.0]))]
        fn new(radius: f64, center: [f64; 2]) -> PyResult<Self> {
            core::Disk::new(radius, center).map(Self).map_err(value_error)
        }
    }
}

shape_class! {
    /// A sphere in 3D. Its interior is the full ball.
    Sphere {
        #[new]
        #[pyo3(signature = (radius=1.0, center=[0.0, 0.0, 0.0]))]
        fn new(radius: f64, center: [f64; 3]) -> PyResult<Self> {
            core::Sphere::new(radius, center).map(Self).map_err(value_error)
        }
    }
}

shape_class! {
    /// A rectangle in 2D, with sides along the axes. Its surface is the outline.
    Rectangle {
        #[new]
        #[pyo3(signature = (size=[1.0, 1.0], center=[0.0, 0.0]))]
        fn new(size: [f64; 2], center: [f64; 2]) -> PyResult<Self> {
            core::Rectangle::new(size, center).map(Self).map_err(value_error)
        }
    }
}

shape_class! {
    /// A box in 3D, with sides along the axes. A cube has equal sizes.
    Cuboid {
        #[new]
        #[pyo3(signature = (size=[1.0, 1.0, 1.0], center=[0.0, 0.0, 0.0]))]
        fn new(size: [f64; 3], center: [f64; 3]) -> PyResult<Self> {
            core::Cuboid::new(size, center).map(Self).map_err(value_error)
        }
    }
}

shape_class! {
    /// A triangle in 2D, given by its 3 vertices. Its surface is the outline.
    Triangle {
        #[new]
        fn new(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> PyResult<Self> {
            core::Triangle::new([a, b, c]).map(Self).map_err(value_error)
        }
    }
}

shape_class! {
    /// A cylinder in 3D, with its axis along z and its center at half its
    /// height. Its surface is the side and the two end disks.
    Cylinder {
        #[new]
        #[pyo3(signature = (radius=1.0, height=1.0, center=[0.0, 0.0, 0.0]))]
        fn new(radius: f64, height: f64, center: [f64; 3]) -> PyResult<Self> {
            core::Cylinder::new(radius, height, center).map(Self).map_err(value_error)
        }
    }
}

shape_class! {
    /// A tetrahedron in 3D, given by its 4 vertices. Its surface is its 4
    /// faces.
    Tetrahedron {
        #[new]
        fn new(a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]) -> PyResult<Self> {
            core::Tetrahedron::new([a, b, c, d]).map(Self).map_err(value_error)
        }
    }
}
