//! The class for a shape given by a formula. It can be in 2D or in 3D.

use std::sync::Arc;

use numpy::{PyArray1, PyArray2, PyArray3, PyArrayMethods};
use pyo3::{exceptions::PyValueError, prelude::*};
use ubiquitous_umbrella as core;
use ubiquitous_umbrella::{Region, Shape};

use crate::{
    average::{average, Numbers, Wanted},
    combine::{self, AnyShape, Operation},
    shapes::{check, read_vertices, sample, Report},
};

/// A shape given by a formula, in 2D or in 3D.
///
/// The formula is a text, like "x^2 + y^2 + z^2 - 1". The interior is where it
/// is below 0, inside the box from low to high. The surface is where it is 0.
/// With 2 numbers in low and high, the shape is in 2D and the formula has only
/// x and y.
///
/// A formula can use numbers, pi, + - * /, ^ with a whole number, sqrt, abs,
/// min, max, sin and cos. The angles are in radians.
///
/// The box is a part of the shape. A shape that goes out of the box is cut
/// there, and the flat cut is a part of the surface.
///
/// The points on the surface are uniform, except in the unclear_cells. A
/// formula raises a ValueError when these cells are not tiny.
#[pyclass(frozen)]
pub struct Formula(Kind);

enum Kind {
    Flat(Arc<core::Formula<2>>),
    Solid(Arc<core::Formula<3>>),
}

/// Does the same for the two kinds.
macro_rules! for_both {
    ($formula:expr, $shape:ident => $result:expr) => {
        match &$formula.0 {
            Kind::Flat($shape) => $result,
            Kind::Solid($shape) => $result,
        }
    };
}

fn create<const D: usize>(
    py: Python<'_>,
    formula: &str,
    low: [f64; D],
    high: [f64; D],
) -> PyResult<Arc<core::Formula<D>>> {
    // This can take seconds, so let other threads run.
    py.detach(|| core::Formula::new(formula, low, high))
        .map(Arc::new)
        .map_err(|error| PyValueError::new_err(error.to_string()))
}

impl Formula {
    pub fn any(&self) -> AnyShape {
        for_both!(self, shape => combine::any(shape.clone()))
    }
}

#[pymethods]
impl Formula {
    #[new]
    fn new(py: Python<'_>, formula: &str, low: Vec<f64>, high: Vec<f64>) -> PyResult<Self> {
        let kind = match (&low[..], &high[..]) {
            (&[a, b], &[c, d]) => Kind::Flat(create(py, formula, [a, b], [c, d])?),
            (&[a, b, c], &[d, e, f]) => Kind::Solid(create(py, formula, [a, b, c], [d, e, f])?),
            _ => {
                return Err(PyValueError::new_err(
                    "low and high must both have 2 numbers, or both have 3 numbers",
                ))
            }
        };
        Ok(Self(kind))
    }

    /// Return n uniform points inside the shape, one per row.
    ///
    /// With even=True, the points avoid the groups and gaps of random points.
    /// Use a power of 2 for n, and all the points.
    #[pyo3(signature = (n, seed=None, *, even=false))]
    fn sample_interior<'py>(
        &self,
        py: Python<'py>,
        n: usize,
        seed: Option<u64>,
        even: bool,
    ) -> PyResult<Bound<'py, PyArray2<f64>>> {
        for_both!(self, shape => {
            sample(py, n, seed, |out, seed| match even {
                true => shape.fill_interior_even(out, seed),
                false => shape.fill_interior(out, seed),
            })
        })
    }

    /// Return n uniform points on the surface, one per row.
    ///
    /// even=True changes nothing yet for the surface of a formula: the points
    /// are random points.
    #[pyo3(signature = (n, seed=None, *, even=false))]
    fn sample_surface<'py>(
        &self,
        py: Python<'py>,
        n: usize,
        seed: Option<u64>,
        even: bool,
    ) -> PyResult<Bound<'py, PyArray2<f64>>> {
        for_both!(self, shape => {
            sample(py, n, seed, |out, seed| match even {
                true => shape.fill_surface_even(out, seed),
                false => shape.fill_surface(out, seed),
            })
        })
    }

    /// The Python function `check` uses this.
    fn _check(&self, py: Python<'_>, points: &Bound<'_, PyAny>, surface: bool) -> PyResult<Report> {
        for_both!(self, shape => check(py, &**shape, points, surface))
    }

    /// The Python function `average` uses this.
    fn _average(
        &self,
        py: Python<'_>,
        function: &Bound<'_, PyAny>,
        surface: bool,
        wanted: Wanted,
    ) -> PyResult<Numbers> {
        for_both!(self, shape => average(py, &**shape, function, surface, wanted))
    }

    /// Tell for each point if it is inside the shape.
    ///
    /// The points are an array with one point per row. The result is an array
    /// of n booleans. Very close to the surface, rounding can give one answer
    /// or the other.
    fn contains<'py>(
        &self,
        py: Python<'py>,
        points: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyArray1<bool>>> {
        for_both!(self, shape => {
            combine::contains(py, &**shape, &read_vertices(points, "points")?)
        })
    }

    /// Return the lowest and the highest corner of a box around the shape, as
    /// the 2 rows of an array.
    ///
    /// It can be larger than needed, but it is never larger than the box of
    /// the formula.
    fn bounds<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<f64>>> {
        for_both!(self, shape => combine::bounds(py, &**shape))
    }

    /// It is always None, because the exact size is not known. See
    /// interior_size_bounds.
    fn interior_size(&self) -> Option<f64> {
        for_both!(self, shape => shape.interior_size())
    }

    /// Return two numbers. It is proven that the size of the interior is
    /// between them: an area in 2D, a volume in 3D.
    fn interior_size_bounds(&self) -> (f64, f64) {
        for_both!(self, shape => shape.interior_size_bounds().into())
    }

    /// It is always None, because the size of the surface is not known.
    fn surface_size(&self) -> Option<f64> {
        for_both!(self, shape => shape.surface_size())
    }

    /// Return the cells where the surface is not clear, as an array of shape
    /// (cells, 2, dimensions) with the low and the high corner of each cell.
    ///
    /// They are tiny, and most formulas have none. They are around the tip of
    /// a cone, or where the surface crosses itself. sample_surface gives no
    /// points in them.
    fn unclear_cells<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray3<f64>>> {
        for_both!(self, shape => {
            let cells = shape.unclear_cells();
            let dimensions = shape.bounds()[0].len();
            let numbers: Vec<f64> = cells.iter().flatten().flatten().copied().collect();
            PyArray1::from_vec(py, numbers).reshape([cells.len(), 2, dimensions])
        })
    }

    /// Join two shapes: the points in at least one of them.
    fn __or__(&self, other: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        Operation::Union.apply(self.any(), other)
    }

    /// Keep the common part: the points in both shapes.
    fn __and__(&self, other: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        Operation::Intersection.apply(self.any(), other)
    }

    /// Remove the other shape from this one.
    fn __sub__(&self, other: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        Operation::Difference.apply(self.any(), other)
    }
}
