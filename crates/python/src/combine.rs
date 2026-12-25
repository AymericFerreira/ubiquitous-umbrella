//! What a shape needs for `a | b`, `a & b` and `a - b`, and for `contains`.

use std::sync::Arc;

use numpy::{PyArray1, PyArray2};
use pyo3::{exceptions::PyTypeError, prelude::*};
use rayon::prelude::*;
use ubiquitous_umbrella::{Combined, Region, ShapeError, BLOCK};

use crate::shapes::{read_shape, value_error, Combined2D, Combined3D};

/// Any shape of this package.
pub enum AnyShape {
    Flat(Arc<dyn Region<2>>),
    Solid(Arc<dyn Region<3>>),
}

impl From<Arc<dyn Region<2>>> for AnyShape {
    fn from(shape: Arc<dyn Region<2>>) -> Self {
        Self::Flat(shape)
    }
}

impl From<Arc<dyn Region<3>>> for AnyShape {
    fn from(shape: Arc<dyn Region<3>>) -> Self {
        Self::Solid(shape)
    }
}

/// Forgets which shape it is. The compiler finds the number of dimensions.
pub fn any<const D: usize>(shape: Arc<impl Region<D> + 'static>) -> AnyShape
where
    AnyShape: From<Arc<dyn Region<D>>>,
{
    let shape: Arc<dyn Region<D>> = shape;
    AnyShape::from(shape)
}

#[derive(Clone, Copy)]
pub enum Operation {
    Union,
    Intersection,
    Difference,
}

impl Operation {
    fn join<const D: usize>(
        self,
        a: Arc<dyn Region<D>>,
        b: Arc<dyn Region<D>>,
    ) -> Result<Combined<D>, ShapeError> {
        match self {
            Self::Union => Combined::union(a, b),
            Self::Intersection => Combined::intersection(a, b),
            Self::Difference => Combined::difference(a, b),
        }
    }

    /// Makes the result of an operator of Python.
    pub fn apply(self, a: AnyShape, b: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        let py = b.py();
        let Some(b) = read_shape(b) else {
            // Python then raises its usual error for operators.
            return Ok(py.NotImplemented());
        };
        // The first tries can take some time, so let other threads run.
        match (a, b) {
            (AnyShape::Flat(a), AnyShape::Flat(b)) => {
                let shape = py.detach(|| self.join(a, b)).map_err(value_error)?;
                Ok(Py::new(py, Combined2D::from(shape))?.into_any())
            }
            (AnyShape::Solid(a), AnyShape::Solid(b)) => {
                let shape = py.detach(|| self.join(a, b)).map_err(value_error)?;
                Ok(Py::new(py, Combined3D::from(shape))?.into_any())
            }
            _ => Err(PyTypeError::new_err(
                "cannot combine a 2D shape with a 3D shape",
            )),
        }
    }
}

pub fn contains<'py, const D: usize>(
    py: Python<'py>,
    shape: &impl Region<D>,
    points: &[[f64; D]],
) -> PyResult<Bound<'py, PyArray1<bool>>> {
    let answers = if points.len() <= BLOCK {
        py.detach(|| points.iter().map(|p| shape.contains(*p)).collect())
    } else {
        let pool = crate::pool::current()?;
        py.detach(|| pool.install(|| points.par_iter().map(|p| shape.contains(*p)).collect()))
    };
    Ok(PyArray1::from_vec(py, answers))
}

pub fn bounds<'py, const D: usize>(
    py: Python<'py>,
    shape: &impl Region<D>,
) -> PyResult<Bound<'py, PyArray2<f64>>> {
    let rows = shape.bounds().map(|corner| corner.to_vec());
    Ok(PyArray2::from_vec2(py, &rows)?)
}
