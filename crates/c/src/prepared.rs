//! Shapes with a variable number of vertices. They are prepared once, then
//! used many times.

use std::{
    ffi::{c_char, c_int},
    ptr,
};

use ubiquitous_umbrella::{Mesh, Polygon, Shape, ShapeError, BLOCK};

use crate::{catch, output, pool, read, write_error, write_points, Request};

/// What `umbrella_shape` is in C.
pub struct Prepared {
    shape: AnyShape,
    /// The number of the first vertex and of the first face, for the errors.
    first: usize,
}

enum AnyShape {
    Polygon(Polygon),
    Mesh(Mesh),
}

/// # Safety
///
/// The pointers must have the sizes that the header asks for.
#[no_mangle]
pub unsafe extern "C" fn umbrella_polygon(
    vertices: *const f64,
    vertex_count: usize,
    ring_sizes: *const usize,
    ring_count: usize,
    error: *mut c_char,
    error_size: usize,
) -> *mut Prepared {
    let prepare = || {
        // SAFETY: the caller gives arrays of these sizes.
        let (vertices, sizes) = unsafe {
            (
                read_vertices(vertices, vertex_count)?,
                read(ring_sizes, ring_count)?,
            )
        };
        let rings = split(vertices, sizes).ok_or("wrong number of vertices in the rings")?;
        let (outline, holes) = rings.split_first().ok_or("a polygon needs an outline")?;
        let polygon = Polygon::with_holes(outline, holes).map_err(|e| e.to_string())?;
        Ok(Prepared {
            shape: AnyShape::Polygon(polygon),
            first: 0,
        })
    };
    // SAFETY: the caller gives room for `error_size` characters.
    unsafe { to_pointer(catch(prepare), error, error_size) }
}

/// # Safety
///
/// The pointers must have the sizes that the header asks for.
#[no_mangle]
pub unsafe extern "C" fn umbrella_mesh(
    vertices: *const f64,
    vertex_count: usize,
    faces: *const usize,
    number_count: usize,
    face_sizes: *const usize,
    face_count: usize,
    first: usize,
    error: *mut c_char,
    error_size: usize,
) -> *mut Prepared {
    let prepare = || {
        if first > 1 {
            return Err("the first number must be 0 or 1".to_string());
        }
        // SAFETY: the caller gives arrays of these sizes.
        let (vertices, numbers, sizes) = unsafe {
            (
                read_vertices(vertices, vertex_count)?,
                read(faces, number_count)?,
                read(face_sizes, face_count)?,
            )
        };
        // A number that is too small becomes one that does not exist.
        let numbers: Vec<_> = numbers
            .iter()
            .map(|i| i.checked_sub(first).unwrap_or(usize::MAX))
            .collect();
        let faces = split(&numbers, sizes).ok_or("wrong number of vertices in the faces")?;
        let mesh = Mesh::new(vertices, &faces).map_err(|e| count_from(e, first).to_string())?;
        Ok(Prepared {
            shape: AnyShape::Mesh(mesh),
            first,
        })
    };
    // SAFETY: the caller gives room for `error_size` characters.
    unsafe { to_pointer(catch(prepare), error, error_size) }
}

/// # Safety
///
/// The pointers must have the sizes that the header asks for.
#[no_mangle]
pub unsafe extern "C" fn umbrella_convex_hull(
    points: *const f64,
    point_count: usize,
    error: *mut c_char,
    error_size: usize,
) -> *mut Prepared {
    let prepare = || {
        // SAFETY: the caller gives an array of this size.
        let points = unsafe { read_vertices(points, point_count)? };
        let mesh = Mesh::convex_hull(points).map_err(|e| e.to_string())?;
        Ok(Prepared {
            shape: AnyShape::Mesh(mesh),
            first: 0,
        })
    };
    // SAFETY: the caller gives room for `error_size` characters.
    unsafe { to_pointer(catch(prepare), error, error_size) }
}

/// # Safety
///
/// `shape` must be null, or a shape that is not freed yet.
#[no_mangle]
pub unsafe extern "C" fn umbrella_shape_dimensions(shape: *const Prepared) -> usize {
    // SAFETY: see above.
    match unsafe { shape.as_ref() } {
        Some(prepared) => prepared.dimensions(),
        None => 0,
    }
}

/// # Safety
///
/// `shape` must be null, or a shape that is not freed yet. The pointers must
/// have the sizes that the header asks for.
#[no_mangle]
pub unsafe extern "C" fn umbrella_shape_sample(
    shape: *const Prepared,
    on_surface: c_int,
    seed: u64,
    n: usize,
    out: *mut f64,
    error: *mut c_char,
    error_size: usize,
) -> c_int {
    let result = catch(|| {
        // SAFETY: see above.
        let prepared = unsafe { shape.as_ref() }.ok_or("the shape is missing")?;
        let request = Request {
            on_surface: on_surface != 0,
            seed,
            // SAFETY: the caller gives room for n points.
            out: unsafe { output(out, n, prepared.dimensions())? },
        };
        if n <= BLOCK {
            prepared.fill(request)
        } else {
            pool::current()?.install(|| prepared.fill(request))
        }
    });
    // SAFETY: the caller gives room for `error_size` characters.
    unsafe { write_error(result, error, error_size) }.is_none() as c_int
}

/// # Safety
///
/// `shape` must be null, or a shape that is not freed yet.
#[no_mangle]
pub unsafe extern "C" fn umbrella_shape_free(shape: *mut Prepared) {
    if !shape.is_null() {
        // SAFETY: `to_pointer` made this pointer with a box.
        drop(unsafe { Box::from_raw(shape) });
    }
}

impl Prepared {
    fn dimensions(&self) -> usize {
        match self.shape {
            AnyShape::Polygon(_) => 2,
            AnyShape::Mesh(_) => 3,
        }
    }

    fn fill(&self, request: Request) -> Result<(), String> {
        match &self.shape {
            AnyShape::Polygon(polygon) => write_points(polygon, request),
            AnyShape::Mesh(mesh) => {
                if !request.on_surface {
                    mesh.check_interior()
                        .map_err(|e| count_from(e, self.first).to_string())?;
                }
                write_points(mesh, request);
            }
        }
        Ok(())
    }
}

/// Rust counts vertices and faces from 0. This makes an error count from
/// `first`, like the caller. Each error with such a number must be here.
fn count_from(error: ShapeError, first: usize) -> ShapeError {
    match error {
        ShapeError::TooFewFaceVertices(face) => ShapeError::TooFewFaceVertices(face + first),
        ShapeError::UnknownVertex(face) => ShapeError::UnknownVertex(face + first),
        ShapeError::RepeatedFace(face) => ShapeError::RepeatedFace(face + first),
        ShapeError::FaceNotFlat(face) => ShapeError::FaceNotFlat(face + first),
        ShapeError::SelfIntersectingFace(face) => ShapeError::SelfIntersectingFace(face + first),
        ShapeError::OpenMesh(edge) => ShapeError::OpenMesh(edge.map(|vertex| vertex + first)),
        other => other,
    }
}

/// Cuts a list into parts of these sizes. Returns `None` when the sizes do not
/// add up to the length of the list.
fn split<'a, T>(mut list: &'a [T], sizes: &[usize]) -> Option<Vec<&'a [T]>> {
    let mut parts = Vec::with_capacity(sizes.len());
    for size in sizes {
        let (part, rest) = list.split_at_checked(*size)?;
        parts.push(part);
        list = rest;
    }
    list.is_empty().then_some(parts)
}

/// # Safety
///
/// `vertices` must point to `count` times D numbers. It can be null when
/// `count` is 0.
unsafe fn read_vertices<'a, const D: usize>(
    vertices: *const f64,
    count: usize,
) -> Result<&'a [[f64; D]], String> {
    // An array has the same layout as its numbers.
    // SAFETY: see above.
    unsafe { read(vertices.cast(), count) }
}

/// # Safety
///
/// `error` must have room for `error_size` characters.
unsafe fn to_pointer(
    result: Result<Prepared, String>,
    error: *mut c_char,
    error_size: usize,
) -> *mut Prepared {
    // SAFETY: see above.
    match unsafe { write_error(result, error, error_size) } {
        Some(prepared) => Box::into_raw(Box::new(prepared)),
        None => ptr::null_mut(),
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::CStr;

    use super::*;

    const CORNERS: [f64; 12] = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    const FACES: [usize; 12] = [1, 2, 3, 1, 2, 4, 2, 3, 4, 1, 3, 4];

    fn text(error: &[c_char]) -> String {
        // SAFETY: the library always ends the text with a 0.
        unsafe { CStr::from_ptr(error.as_ptr()) }
            .to_string_lossy()
            .into_owned()
    }

    fn mesh(faces: &[usize], sizes: &[usize], first: usize) -> Result<*mut Prepared, String> {
        let mut error = [0; 256];
        let shape = unsafe {
            umbrella_mesh(
                CORNERS.as_ptr(),
                4,
                faces.as_ptr(),
                faces.len(),
                sizes.as_ptr(),
                sizes.len(),
                first,
                error.as_mut_ptr(),
                error.len(),
            )
        };
        if shape.is_null() {
            Err(text(&error))
        } else {
            Ok(shape)
        }
    }

    fn polygon(vertices: &[f64], sizes: &[usize]) -> Result<*mut Prepared, String> {
        let mut error = [0; 256];
        let shape = unsafe {
            umbrella_polygon(
                vertices.as_ptr(),
                vertices.len() / 2,
                sizes.as_ptr(),
                sizes.len(),
                error.as_mut_ptr(),
                error.len(),
            )
        };
        if shape.is_null() {
            Err(text(&error))
        } else {
            Ok(shape)
        }
    }

    /// Samples the shape, and frees it.
    fn sample(shape: *mut Prepared, on_surface: bool, n: usize) -> Result<Vec<f64>, String> {
        let mut error = [0; 256];
        unsafe {
            let mut out = vec![0.0; n * umbrella_shape_dimensions(shape)];
            let failed = umbrella_shape_sample(
                shape,
                on_surface.into(),
                7,
                n,
                out.as_mut_ptr(),
                error.as_mut_ptr(),
                error.len(),
            );
            umbrella_shape_free(shape);
            if failed == 0 {
                Ok(out)
            } else {
                Err(text(&error))
            }
        }
    }

    #[test]
    fn same_points_as_the_rust_library() {
        let vertices = CORNERS.as_chunks().0;
        let faces: Vec<_> = FACES
            .chunks(3)
            .map(|f| f.iter().map(|i| i - 1).collect::<Vec<_>>())
            .collect();
        let expected = Mesh::new(vertices, &faces).unwrap();
        // One block of points, then several.
        for n in [100, 40_000] {
            let mut points = vec![0.0; 3 * n];
            expected.fill_interior_columns(&mut points, 7);
            assert_eq!(
                sample(mesh(&FACES, &[3; 4], 1).unwrap(), false, n),
                Ok(points.clone())
            );
            expected.fill_surface_columns(&mut points, 7);
            assert_eq!(
                sample(mesh(&FACES, &[3; 4], 1).unwrap(), true, n),
                Ok(points)
            );
        }
    }

    #[test]
    fn a_wrong_mesh_gives_an_error() {
        let error =
            |faces: &[usize], sizes: &[usize], first| mesh(faces, sizes, first).unwrap_err();
        let count = "wrong number of vertices in the faces";
        assert_eq!(error(&FACES, &[3; 3], 1), count);
        assert_eq!(error(&FACES, &[3; 5], 1), count);
        assert_eq!(error(&FACES, &[usize::MAX, 13], 1), count);
        assert!(error(&FACES, &[3; 4], 2).contains("0 or 1"));
        assert!(error(&[], &[], 1).contains("at least one face"));
        assert!(error(&[1, 2], &[2], 1).contains("face 1 of the mesh must have at least 3"));
        assert!(error(&[1, 2], &[2], 0).contains("face 0 of the mesh must have at least 3"));
        let unknown = "face 2 of the mesh uses a vertex that does not exist";
        assert_eq!(error(&[1, 2, 3, 0, 1, 2], &[3, 3], 1), unknown);
        assert_eq!(error(&[1, 2, 3, 1, 2, 5], &[3, 3], 1), unknown);
        assert_eq!(error(&[1, 2, 3, 1, 2, usize::MAX], &[3, 3], 1), unknown);
    }

    #[test]
    fn an_open_mesh_has_only_a_surface() {
        let open = || mesh(&FACES[..9], &[3; 3], 1).unwrap();
        for n in [0, 10] {
            let error = sample(open(), false, n).unwrap_err();
            assert!(error.contains("between vertices 1 and 3 "), "{error}");
        }
        assert!(sample(open(), true, 10).is_ok());
    }

    #[test]
    fn polygon_rings() {
        let vertices = [
            0.0, 0.0, 4.0, 0.0, 4.0, 4.0, 0.0, 4.0, 1.0, 1.0, 2.0, 1.0, 1.0, 2.0,
        ];
        let points = sample(polygon(&vertices, &[4, 3]).unwrap(), false, 1000).unwrap();
        let (x, y) = points.split_at(1000);
        let in_hole = |x: f64, y: f64| x > 1.0 && y > 1.0 && x + y < 3.0;
        assert!(!x.iter().zip(y).any(|(x, y)| in_hole(*x, *y)));

        assert!(polygon(&[], &[]).unwrap_err().contains("outline"));
        assert!(polygon(&vertices, &[7, 1]).unwrap_err().contains("rings"));
        assert!(polygon(&vertices, &[5, 2])
            .unwrap_err()
            .contains("at least 3"));
    }

    #[test]
    fn wrong_pointers_and_counts() {
        let mut error = [0; 10];
        unsafe {
            let (text_start, size) = (error.as_mut_ptr(), error.len());
            assert!(umbrella_convex_hull(ptr::null(), 4, text_start, size).is_null());
            assert!(umbrella_convex_hull(CORNERS.as_ptr(), usize::MAX, text_start, size).is_null());
            assert!(umbrella_convex_hull(CORNERS.as_ptr(), 3, ptr::null_mut(), 0).is_null());
            assert_eq!(umbrella_shape_dimensions(ptr::null()), 0);
            umbrella_shape_free(ptr::null_mut());
            let mut out = [0.0; 3];
            let sample =
                |shape, n, out| umbrella_shape_sample(shape, 0, 1, n, out, text_start, size);
            assert_eq!(sample(ptr::null(), 1, out.as_mut_ptr()), 1);
            let hull = umbrella_convex_hull(CORNERS.as_ptr(), 4, text_start, size);
            assert_eq!(sample(hull, usize::MAX, out.as_mut_ptr()), 1);
            assert_eq!(sample(hull, 1, ptr::null_mut()), 1);
            assert_eq!(sample(hull, 0, ptr::null_mut()), 0);
            assert_eq!(sample(hull, 1, out.as_mut_ptr()), 0);
            umbrella_shape_free(hull);
        }
        // The text is cut to the room that it has.
        assert_eq!(text(&error).len(), 9);
    }
}
