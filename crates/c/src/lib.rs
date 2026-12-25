//! C API. The rules for the callers are in `include/ubiquitous_umbrella.h`.

mod pool;
mod prepared;

use std::{
    ffi::{c_char, c_int, CStr},
    panic::{catch_unwind, AssertUnwindSafe},
    slice,
};

use ubiquitous_umbrella::{
    Capsule, Cone, Cuboid, Cylinder, Disk, Ellipsoid, Polygon, Rectangle, Shape, ShapeError,
    Sphere, Tetrahedron, Torus, Triangle, Triangle3D,
};

struct Request<'a> {
    on_surface: bool,
    seed: u64,
    out: &'a mut [f64],
}

/// # Safety
///
/// `shape` must be a C string.
#[no_mangle]
pub unsafe extern "C" fn umbrella_dimensions(shape: *const c_char) -> usize {
    // SAFETY: the caller gives a C string.
    dimensions(&unsafe { CStr::from_ptr(shape) }.to_string_lossy()).unwrap_or(0)
}

/// # Safety
///
/// The pointers must have the sizes that the header asks for.
#[no_mangle]
pub unsafe extern "C" fn umbrella_sample(
    shape: *const c_char,
    values: *const f64,
    value_count: usize,
    on_surface: c_int,
    seed: u64,
    n: usize,
    out: *mut f64,
    error: *mut c_char,
    error_size: usize,
) -> c_int {
    let result = catch(|| {
        // SAFETY: the caller gives a C string, and `value_count` numbers.
        let (shape, values) = unsafe {
            let shape = CStr::from_ptr(shape).to_string_lossy();
            (shape, read(values, value_count)?)
        };
        let Some(dimensions) = dimensions(&shape) else {
            return Err(format!("unknown shape: {shape}"));
        };
        let request = Request {
            on_surface: on_surface != 0,
            seed,
            // SAFETY: the caller gives room for n points.
            out: unsafe { output(out, n, dimensions)? },
        };
        pool::current()?.install(|| sample(&shape, values, request))
    });
    // SAFETY: the caller gives room for `error_size` characters.
    unsafe { write_error(result, error, error_size) }.is_none() as c_int
}

/// A panic must not reach C, so it becomes an error too.
fn catch<T>(work: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(work)).unwrap_or_else(|_| Err("internal error".to_string()))
}

/// Returns the value, or writes the error for C.
///
/// # Safety
///
/// `error` must have room for `error_size` characters.
unsafe fn write_error<T>(
    result: Result<T, String>,
    error: *mut c_char,
    error_size: usize,
) -> Option<T> {
    let text = match result {
        Ok(value) => return Some(value),
        Err(text) => text,
    };
    if error_size > 0 && !error.is_null() {
        let length = text.len().min(error_size - 1);
        // SAFETY: see above.
        unsafe {
            error.copy_from_nonoverlapping(text.as_ptr().cast(), length);
            *error.add(length) = 0;
        }
    }
    None
}

/// # Safety
///
/// `values` must point to `count` values. It can be null when `count` is 0.
unsafe fn read<'a, T>(values: *const T, count: usize) -> Result<&'a [T], String> {
    if count == 0 {
        return Ok(&[]);
    }
    if values.is_null() || count > isize::MAX as usize / size_of::<T>() {
        return Err("wrong size of an array".to_string());
    }
    // SAFETY: see above.
    Ok(unsafe { slice::from_raw_parts(values, count) })
}

/// # Safety
///
/// `out` must have room for `n` points. It can be null when `n` is 0.
unsafe fn output<'a>(out: *mut f64, n: usize, dimensions: usize) -> Result<&'a mut [f64], String> {
    if n == 0 {
        return Ok(&mut []);
    }
    if out.is_null() {
        return Err("there is no room for the points".to_string());
    }
    let size = n
        .checked_mul(dimensions)
        .filter(|size| *size <= isize::MAX as usize / size_of::<f64>())
        .ok_or("too many points")?;
    // SAFETY: see above.
    Ok(unsafe { slice::from_raw_parts_mut(out, size) })
}

fn dimensions(shape: &str) -> Option<usize> {
    match shape {
        "disk" | "rectangle" | "triangle" | "polygon" => Some(2),
        "sphere" | "cuboid" | "cylinder" | "cone" | "capsule" | "ellipsoid" | "torus"
        | "tetrahedron" | "triangle3d" => Some(3),
        _ => None,
    }
}

fn sample(shape: &str, values: &[f64], request: Request) -> Result<(), String> {
    match (shape, values) {
        ("disk", &[r, x, y]) => fill(Disk::new(r, [x, y]), request),
        ("rectangle", &[a, b, x, y]) => fill(Rectangle::new([a, b], [x, y]), request),
        ("triangle", &[..]) if values.len() == 6 => fill(Triangle::new(vertices(values)), request),
        ("polygon", &[..]) if values.len().is_multiple_of(2) => {
            fill(Polygon::new(values.as_chunks().0), request)
        }
        ("sphere", &[r, x, y, z]) => fill(Sphere::new(r, [x, y, z]), request),
        ("cuboid", &[a, b, c, x, y, z]) => fill(Cuboid::new([a, b, c], [x, y, z]), request),
        ("cylinder", &[r, h, x, y, z]) => fill(Cylinder::new(r, h, [x, y, z]), request),
        ("cone", &[r, h, x, y, z]) => fill(Cone::new(r, h, [x, y, z]), request),
        ("capsule", &[r, h, x, y, z]) => fill(Capsule::new(r, h, [x, y, z]), request),
        ("ellipsoid", &[a, b, c, x, y, z]) => fill(Ellipsoid::new([a, b, c], [x, y, z]), request),
        ("torus", &[a, b, x, y, z]) => fill(Torus::new(a, b, [x, y, z]), request),
        ("tetrahedron", &[..]) if values.len() == 12 => {
            fill(Tetrahedron::new(vertices(values)), request)
        }
        ("triangle3d", &[..]) if values.len() == 9 => {
            fill(Triangle3D::new(vertices(values)), request)
        }
        _ => Err(format!("wrong number of values for a {shape}")),
    }
}

/// `values` must have exactly N times D numbers.
fn vertices<const D: usize, const N: usize>(values: &[f64]) -> [[f64; D]; N] {
    std::array::from_fn(|i| std::array::from_fn(|j| values[i * D + j]))
}

fn write_points<const D: usize>(shape: &impl Shape<D>, request: Request) {
    if request.on_surface {
        shape.fill_surface_columns(request.out, request.seed);
    } else {
        shape.fill_interior_columns(request.out, request.seed);
    }
}

fn fill<const D: usize>(
    shape: Result<impl Shape<D>, ShapeError>,
    request: Request,
) -> Result<(), String> {
    write_points(&shape.map_err(|e| e.to_string())?, request);
    Ok(())
}
