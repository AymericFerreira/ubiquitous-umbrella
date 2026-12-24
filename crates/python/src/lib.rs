//! Python API. All the math is in the `ubiquitous-umbrella` crate.

mod pool;

use pyo3::prelude::*;

#[pymodule]
mod _core {
    use numpy::{PyArray2, PyArrayMethods};
    use pyo3::{
        exceptions::{PyOSError, PyValueError},
        prelude::*,
    };
    use ubiquitous_umbrella as core;
    use ubiquitous_umbrella::Shape;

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

    /// A disk in 2D. Its surface is the circle.
    #[pyclass(frozen)]
    struct Disk(core::Disk);

    #[pymethods]
    impl Disk {
        #[new]
        #[pyo3(signature = (radius=1.0, center=[0.0, 0.0]))]
        fn new(radius: f64, center: [f64; 2]) -> PyResult<Self> {
            core::Disk::new(radius, center)
                .map(Self)
                .map_err(value_error)
        }

        /// Return n uniform points inside the disk, as an (n, 2) array.
        #[pyo3(signature = (n, seed=None))]
        fn sample_interior<'py>(
            &self,
            py: Python<'py>,
            n: usize,
            seed: Option<u64>,
        ) -> PyResult<Bound<'py, PyArray2<f64>>> {
            sample(py, n, seed, |out, seed| self.0.fill_interior(out, seed))
        }

        /// Return n uniform points on the circle, as an (n, 2) array.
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

    /// A sphere in 3D. Its interior is the full ball.
    #[pyclass(frozen)]
    struct Sphere(core::Sphere);

    #[pymethods]
    impl Sphere {
        #[new]
        #[pyo3(signature = (radius=1.0, center=[0.0, 0.0, 0.0]))]
        fn new(radius: f64, center: [f64; 3]) -> PyResult<Self> {
            core::Sphere::new(radius, center)
                .map(Self)
                .map_err(value_error)
        }

        /// Return n uniform points inside the ball, as an (n, 3) array.
        #[pyo3(signature = (n, seed=None))]
        fn sample_interior<'py>(
            &self,
            py: Python<'py>,
            n: usize,
            seed: Option<u64>,
        ) -> PyResult<Bound<'py, PyArray2<f64>>> {
            sample(py, n, seed, |out, seed| self.0.fill_interior(out, seed))
        }

        /// Return n uniform points on the sphere, as an (n, 3) array.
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
}
