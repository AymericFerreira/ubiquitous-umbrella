//! The class for STEP files.

use std::path::PathBuf;

use pyo3::{exceptions::PyValueError, prelude::*};
use ubiquitous_umbrella as core;

use crate::shapes::CadSolid;

/// The solids of a STEP file, the format that most CAD programs can write.
///
/// The points are on the exact surfaces of the file. No triangles are used.
///
/// It reads faces that are a plane, a cylinder, a cone, a sphere or a torus. A
/// solid with a free surface (a B-spline) raises a ValueError: this is not
/// supported yet. Open surfaces, triangles, colors and notes are not read.
#[pyclass(frozen)]
pub struct StepFile {
    solids: Vec<Py<CadSolid>>,
    unit: Option<String>,
}

#[pymethods]
impl StepFile {
    #[new]
    fn new(py: Python<'_>, path: PathBuf) -> PyResult<Self> {
        // This can take seconds, so let other threads run.
        let file = py.detach(|| {
            let content = std::fs::read(path)?;
            core::StepFile::read(&content).map_err(|error| PyValueError::new_err(error.to_string()))
        })?;
        let unit = file.unit().map(Into::into);
        let solids = file.into_solids().into_iter();
        let solids = solids.map(|solid| Py::new(py, CadSolid::from(solid)));
        Ok(Self {
            solids: solids.collect::<PyResult<_>>()?,
            unit,
        })
    }

    /// All the solids. A part of an assembly comes at its place, as many times
    /// as it is used. The order is always the same for the same file.
    #[getter]
    fn solids(&self, py: Python<'_>) -> Vec<Py<CadSolid>> {
        self.solids
            .iter()
            .map(|solid| solid.clone_ref(py))
            .collect()
    }

    /// The unit of all the lengths, such as "millimetre" or "inch". It is None
    /// when the file does not tell it. The numbers stay in this unit.
    #[getter]
    fn unit(&self) -> Option<&str> {
        self.unit.as_deref()
    }
}
