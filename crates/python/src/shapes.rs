use std::sync::Arc;

use numpy::{PyArray1, PyArray2, PyArrayDyn, PyArrayMethods, PyUntypedArrayMethods};
use pyo3::{
    exceptions::{PyOSError, PyValueError},
    prelude::*,
    types::PyDict,
};
use ubiquitous_umbrella::{Region, Shape};

use crate::{
    average::{average, Numbers, Wanted},
    combine::{self, AnyShape, Operation},
    formula::Formula,
};

/// The Rust shapes, with the names of the Python classes.
mod core {
    pub use ubiquitous_umbrella::*;
    pub type Combined2D = Combined<2>;
    pub type Combined3D = Combined<3>;
}

pub fn value_error(error: core::ShapeError) -> PyErr {
    let hint = match error {
        core::ShapeError::OpenMesh(_) => {
            ". Mesh has options for this: join_corners and close_holes"
        }
        core::ShapeError::JoinedFaces(_) => ". Mesh has an option for this: fill_overlaps=True",
        _ => "",
    };
    PyValueError::new_err(format!("{error}{hint}"))
}

/// Creates an (n, D) array and fills it without holding the GIL.
pub fn sample<'py, const D: usize>(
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

/// Reads vertices from any array or sequence with D numbers for each vertex.
/// The name is for the error message.
pub fn read_vertices<const D: usize>(
    vertices: &Bound<'_, PyAny>,
    name: &str,
) -> PyResult<Vec<[f64; D]>> {
    // numpy.array makes a copy without gaps, whatever the input is.
    let py = vertices.py();
    let numpy = py.import("numpy")?;
    let options = PyDict::new(py);
    options.set_item("dtype", numpy.getattr("float64")?)?;
    options.set_item("order", "C")?;
    let array = numpy
        .call_method("array", (vertices,), Some(&options))?
        .cast_into::<PyArrayDyn<f64>>()?;
    let array = array.try_readonly()?;
    if !array.is_empty() && !matches!(array.shape(), [_, width] if *width == D) {
        let group = if D == 2 { "pairs" } else { "groups of 3" };
        return Err(PyValueError::new_err(format!(
            "{name} must be {group} of numbers, or an array of shape (n, {D})"
        )));
    }
    Ok(array.as_slice()?.as_chunks::<D>().0.to_vec())
}

/// Reads lists of vertex numbers, or an integer array with one face per row.
fn read_faces(faces: &Bound<'_, PyAny>) -> PyResult<Vec<Vec<usize>>> {
    // A list of whole numbers is much faster to read than an array.
    let list = match faces.getattr("tolist") {
        Ok(to_list) => to_list.call0()?,
        Err(_) => faces.clone(),
    };
    let read = || -> PyResult<Vec<Vec<usize>>> {
        list.try_iter()?
            .map(|face| face?.try_iter()?.map(|i| i?.extract()).collect())
            .collect()
    };
    read().map_err(|_| {
        PyValueError::new_err(
            "faces must be lists of vertex numbers (0 or more), or an integer array of shape (m, 3)",
        )
    })
}

/// The numbers of a report: verdict, p-value, misplaced share, smallest share
/// that can be seen, then the place and the density of the crowded and the
/// empty region.
pub type Report = (
    &'static str,
    f64,
    f64,
    f64,
    (Vec<f64>, f64),
    (Vec<f64>, f64),
);

/// Compares points with uniform points of the shape.
pub fn check<const D: usize>(
    py: Python<'_>,
    shape: &impl Shape<D>,
    points: &Bound<'_, PyAny>,
    surface: bool,
) -> PyResult<Report> {
    let points = read_vertices::<D>(points, "points")?;
    let part = if surface {
        core::Part::Surface
    } else {
        shape.check_interior().map_err(value_error)?;
        core::Part::Interior
    };
    let pool = crate::pool::current()?;
    let report = py
        .detach(|| pool.install(|| core::check_points(shape, part, &points)))
        .map_err(|e| PyValueError::new_err(e.to_string()))?;
    let verdict = match report.verdict {
        core::Verdict::Uniform => "uniform",
        core::Verdict::TooEven => "too even",
        core::Verdict::Repeated => "repeated",
        core::Verdict::NotUniform => "not uniform",
    };
    let region = |region: core::Density<D>| (region.place.to_vec(), region.times);
    Ok((
        verdict,
        report.p_value,
        report.misplaced,
        report.smallest_seen,
        region(report.crowded),
        region(report.empty),
    ))
}

/// Defines a Python class for a shape. Only the constructor is different.
macro_rules! shape_class {
    ($(#[$doc:meta])* $name:ident { $($constructor:tt)* }) => {
        $(#[$doc])*
        #[pyclass(frozen)]
        pub struct $name(Arc<core::$name>);

        impl From<core::$name> for $name {
            fn from(shape: core::$name) -> Self {
                Self(Arc::new(shape))
            }
        }

        impl $name {
            fn any(&self) -> AnyShape {
                combine::any(self.0.clone())
            }
        }

        #[pymethods]
        impl $name {
            $($constructor)*

            /// Return n uniform points inside the shape, one per row.
            ///
            /// With even=True, the points avoid the groups and gaps of random
            /// points. The mean of a smooth function over them is much closer
            /// to the exact one. Use a power of 2 for n, and all the points.
            #[pyo3(signature = (n, seed=None, *, even=false))]
            fn sample_interior<'py>(
                &self,
                py: Python<'py>,
                n: usize,
                seed: Option<u64>,
                even: bool,
            ) -> PyResult<Bound<'py, PyArray2<f64>>> {
                self.0.check_interior().map_err(value_error)?;
                sample(py, n, seed, |out, seed| match even {
                    true => self.0.fill_interior_even(out, seed),
                    false => self.0.fill_interior(out, seed),
                })
            }

            /// Return n uniform points on the boundary, one per row.
            ///
            /// With even=True, the points avoid the groups and gaps of random
            /// points. The mean of a smooth function over them is much closer
            /// to the exact one. Use a power of 2 for n, and all the points.
            #[pyo3(signature = (n, seed=None, *, even=false))]
            fn sample_surface<'py>(
                &self,
                py: Python<'py>,
                n: usize,
                seed: Option<u64>,
                even: bool,
            ) -> PyResult<Bound<'py, PyArray2<f64>>> {
                sample(py, n, seed, |out, seed| match even {
                    true => self.0.fill_surface_even(out, seed),
                    false => self.0.fill_surface(out, seed),
                })
            }

            /// Tell for each point if it is inside the shape.
            ///
            /// The points are an array with one point per row. The result is
            /// an array of n booleans. Very close to the boundary, rounding
            /// can give one answer or the other.
            fn contains<'py>(
                &self,
                py: Python<'py>,
                points: &Bound<'py, PyAny>,
            ) -> PyResult<Bound<'py, PyArray1<bool>>> {
                combine::contains(py, &*self.0, &read_vertices(points, "points")?)
            }

            /// Return the lowest and the highest corner of a box around the
            /// shape, as the 2 rows of an array.
            ///
            /// It is the smallest box with sides along the axes. Only for a
            /// combination of shapes, it can be larger than needed.
            fn bounds<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<f64>>> {
                combine::bounds(py, &*self.0)
            }

            /// Return the size of the interior: an area in 2D, a volume in 3D.
            ///
            /// It is None when no exact size is known: for a combination of
            /// shapes, and for a closed Mesh that is not a convex hull. See
            /// interior_size_bounds.
            fn interior_size(&self) -> Option<f64> {
                self.0.interior_size()
            }

            /// Return two numbers. The size of the interior is between them,
            /// except for rounding. Both are the same when the size is known.
            fn interior_size_bounds(&self) -> (f64, f64) {
                self.0.interior_size_bounds().into()
            }

            /// Return the size of the surface: a length in 2D, an area in 3D.
            ///
            /// It is None for a combination of shapes.
            fn surface_size(&self) -> Option<f64> {
                self.0.surface_size()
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

            /// The Python function `check` uses this.
            fn _check(
                &self,
                py: Python<'_>,
                points: &Bound<'_, PyAny>,
                surface: bool,
            ) -> PyResult<Report> {
                check(py, &*self.0, points, surface)
            }

            /// The Python function `average` uses this.
            fn _average(
                &self,
                py: Python<'_>,
                function: &Bound<'_, PyAny>,
                surface: bool,
                wanted: Wanted,
            ) -> PyResult<Numbers> {
                average(py, &*self.0, function, surface, wanted)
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
            core::Disk::new(radius, center).map(Self::from).map_err(value_error)
        }
    }
}

shape_class! {
    /// A sphere in 3D. Its interior is the full ball.
    Sphere {
        #[new]
        #[pyo3(signature = (radius=1.0, center=[0.0, 0.0, 0.0]))]
        fn new(radius: f64, center: [f64; 3]) -> PyResult<Self> {
            core::Sphere::new(radius, center).map(Self::from).map_err(value_error)
        }
    }
}

shape_class! {
    /// A rectangle in 2D, with sides along the axes. Its surface is the outline.
    Rectangle {
        #[new]
        #[pyo3(signature = (size=[1.0, 1.0], center=[0.0, 0.0]))]
        fn new(size: [f64; 2], center: [f64; 2]) -> PyResult<Self> {
            core::Rectangle::new(size, center).map(Self::from).map_err(value_error)
        }
    }
}

shape_class! {
    /// A box in 3D, with sides along the axes. A cube has equal sizes.
    Cuboid {
        #[new]
        #[pyo3(signature = (size=[1.0, 1.0, 1.0], center=[0.0, 0.0, 0.0]))]
        fn new(size: [f64; 3], center: [f64; 3]) -> PyResult<Self> {
            core::Cuboid::new(size, center).map(Self::from).map_err(value_error)
        }
    }
}

shape_class! {
    /// A triangle in 2D, given by its 3 vertices. Its surface is the outline.
    Triangle {
        #[new]
        fn new(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> PyResult<Self> {
            core::Triangle::new([a, b, c]).map(Self::from).map_err(value_error)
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
            core::Cylinder::new(radius, height, center).map(Self::from).map_err(value_error)
        }
    }
}

shape_class! {
    /// A tetrahedron in 3D, given by its 4 vertices. Its surface is its 4
    /// faces.
    Tetrahedron {
        #[new]
        fn new(a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]) -> PyResult<Self> {
            core::Tetrahedron::new([a, b, c, d]).map(Self::from).map_err(value_error)
        }
    }
}

shape_class! {
    /// A polygon in 2D, given by its vertices in order. Its surface is the
    /// outline, and the outlines of its holes.
    ///
    /// The vertices are pairs of numbers, or an array of shape (n, 2). Do not
    /// repeat the first vertex at the end. The polygon can be convex or not,
    /// but its outline must not cross or touch itself.
    ///
    /// The holes are a list. Each hole has its own vertices, in the same
    /// format. The holes must be inside the outline. They must not touch or
    /// overlap each other, and they must not touch the outline.
    Polygon {
        #[new]
        #[pyo3(signature = (vertices, holes=None))]
        fn new(
            py: Python<'_>,
            vertices: &Bound<'_, PyAny>,
            holes: Option<&Bound<'_, PyAny>>,
        ) -> PyResult<Self> {
            let vertices = read_vertices(vertices, "vertices")?;
            let holes = match holes {
                Some(holes) => holes
                    .try_iter()?
                    .map(|hole| read_vertices(&hole?, "holes must be a list, and each hole"))
                    .collect::<PyResult<Vec<_>>>()?,
                None => Vec::new(),
            };
            // Many vertices can take seconds, so let other threads run.
            py.detach(|| core::Polygon::with_holes(&vertices, &holes))
                .map(Self::from)
                .map_err(value_error)
        }
    }
}

shape_class! {
    /// A shape in 3D made of flat faces. Its surface is the faces.
    ///
    /// The vertices are groups of 3 numbers, or an array of shape (n, 3). Each
    /// face is a list of 3 or more vertex numbers, counted from 0, in order
    /// around the face. An integer array of shape (m, 3) is fine too.
    ///
    /// The interior exists only when the mesh is closed: each edge belongs to
    /// 2 faces, or to another even number of faces. Otherwise
    /// sample_interior raises a ValueError. The surface always works.
    ///
    /// The direction of the faces does not matter. A closed surface inside
    /// another one makes a cavity. Parts must not overlap, and the mesh must
    /// not cross itself: this is not checked, and the common space then counts
    /// as outside.
    ///
    /// Three options help with damaged meshes and with parts that overlap:
    ///
    /// - join_corners is a distance. Vertices that are not farther apart become
    ///   one vertex, and a vertex this close to an open edge is put into it.
    ///   This closes cracks. Use a distance much smaller than the details.
    /// - close_holes=True closes each hole with triangles between its own
    ///   vertices. This is a guess: nothing tells what was there.
    /// - fill_overlaps=True makes the solid all that any part covers. The
    ///   surface is then only the outside. The faces of a part must all point
    ///   outward, and those of a cavity toward the cavity. The mesh must be
    ///   closed.
    Mesh {
        #[new]
        #[pyo3(signature = (
            vertices, faces, *, join_corners=None, close_holes=false, fill_overlaps=false
        ))]
        fn new(
            py: Python<'_>,
            vertices: &Bound<'_, PyAny>,
            faces: &Bound<'_, PyAny>,
            join_corners: Option<f64>,
            close_holes: bool,
            fill_overlaps: bool,
        ) -> PyResult<Self> {
            let vertices = read_vertices(vertices, "vertices")?;
            let faces = read_faces(faces)?;
            let mut options = core::MeshOptions::new();
            if let Some(distance) = join_corners {
                options = options.join_corners(distance);
            }
            if close_holes {
                options = options.close_holes();
            }
            if fill_overlaps {
                options = options.fill_overlaps();
            }
            py.detach(|| core::Mesh::with_options(&vertices, &faces, &options))
                .map(Self::from)
                .map_err(value_error)
        }

        /// Create the smallest convex solid that holds all the points.
        ///
        /// Give only the corners, in any order. Points inside the solid are
        /// ignored, so it cannot have inward corners, holes or cavities. For
        /// such a solid, give the faces: Mesh(vertices, faces).
        #[staticmethod]
        fn convex_hull(py: Python<'_>, points: &Bound<'_, PyAny>) -> PyResult<Self> {
            let points = read_vertices(points, "points")?;
            py.detach(|| core::Mesh::convex_hull(&points))
                .map(Self::from)
                .map_err(value_error)
        }
    }
}

shape_class! {
    /// An ellipsoid in 3D, with its axes along x, y and z. Its interior is
    /// the full volume.
    Ellipsoid {
        #[new]
        #[pyo3(signature = (radii=[1.0, 1.0, 1.0], center=[0.0, 0.0, 0.0]))]
        fn new(radii: [f64; 3], center: [f64; 3]) -> PyResult<Self> {
            core::Ellipsoid::new(radii, center).map(Self::from).map_err(value_error)
        }
    }
}

shape_class! {
    /// A torus in 3D: a tube bent into a ring around the z axis.
    ///
    /// The major radius goes from the center of the ring to the middle of the
    /// tube. The minor radius is the radius of the tube. It must not be
    /// larger than the major radius. The interior is the inside of the tube.
    Torus {
        #[new]
        #[pyo3(signature = (major_radius=1.0, minor_radius=0.5, center=[0.0, 0.0, 0.0]))]
        fn new(major_radius: f64, minor_radius: f64, center: [f64; 3]) -> PyResult<Self> {
            core::Torus::new(major_radius, minor_radius, center).map(Self::from).map_err(value_error)
        }
    }
}

shape_class! {
    /// A cone in 3D, with its axis along z and its tip at the top.
    ///
    /// Its center is at half its height, like for a cylinder. Its surface is
    /// the side and the base disk.
    Cone {
        #[new]
        #[pyo3(signature = (radius=1.0, height=1.0, center=[0.0, 0.0, 0.0]))]
        fn new(radius: f64, height: f64, center: [f64; 3]) -> PyResult<Self> {
            core::Cone::new(radius, height, center).map(Self::from).map_err(value_error)
        }
    }
}

shape_class! {
    /// A capsule in 3D, with its axis along z: a cylinder with a half ball on
    /// each end.
    ///
    /// The height is the length of the cylinder part only, between the two
    /// half balls. So the total length is height + 2 * radius. The center is
    /// in the middle.
    Capsule {
        #[new]
        #[pyo3(signature = (radius=1.0, height=1.0, center=[0.0, 0.0, 0.0]))]
        fn new(radius: f64, height: f64, center: [f64; 3]) -> PyResult<Self> {
            core::Capsule::new(radius, height, center).map(Self::from).map_err(value_error)
        }
    }
}

shape_class! {
    /// A flat triangle in 3D space, given by its 3 vertices. Its interior is
    /// its area. Its surface is the outline, like for the 2D Triangle.
    Triangle3D {
        #[new]
        fn new(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> PyResult<Self> {
            core::Triangle3D::new([a, b, c]).map(Self::from).map_err(value_error)
        }
    }
}

shape_class! {
    /// A 2D shape made from other shapes. Create it with an operator:
    ///
    /// - a | b joins two shapes: the points in at least one of them.
    /// - a & b keeps the common part: the points in both shapes.
    /// - a - b removes the second shape from the first one.
    ///
    /// Its surface is the boundary of the result. A combination can be a part
    /// of another one.
    Combined2D {}
}

shape_class! {
    /// A 3D shape made from other shapes. Create it with an operator:
    ///
    /// - a | b joins two shapes: the points in at least one of them.
    /// - a & b keeps the common part: the points in both shapes.
    /// - a - b removes the second shape from the first one.
    ///
    /// Its surface is the boundary of the result. A combination can be a part
    /// of another one.
    Combined3D {}
}

/// Returns nothing when the object is not a shape of this package.
pub fn read_shape(object: &Bound<'_, PyAny>) -> Option<AnyShape> {
    macro_rules! first_match {
        ($($name:ident)*) => {
            $(if let Ok(shape) = object.cast::<$name>() {
                return Some(shape.get().any());
            })*
        };
    }
    first_match! {
        Disk Rectangle Triangle Polygon Combined2D
        Sphere Cuboid Cylinder Cone Capsule Ellipsoid Torus Tetrahedron Mesh Combined3D Triangle3D
        Formula
    }
    None
}
