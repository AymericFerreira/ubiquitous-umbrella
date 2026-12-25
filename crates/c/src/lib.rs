//! C API. The rules for the callers are in `include/ubiquitous_umbrella.h`.

mod pool;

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
    // A panic must not reach C, so it becomes an error too.
    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: the caller gives a C string, and `value_count` numbers.
        let (shape, values) = unsafe {
            let shape = CStr::from_ptr(shape).to_string_lossy();
            (shape, read(values, value_count))
        };
        let Some(dimensions) = dimensions(&shape) else {
            return Err(format!("unknown shape: {shape}"));
        };
        let out = if n == 0 {
            &mut []
        } else {
            let size = n.checked_mul(dimensions).ok_or("too many points")?;
            // SAFETY: the caller gives room for this many numbers.
            unsafe { slice::from_raw_parts_mut(out, size) }
        };
        let request = Request {
            on_surface: on_surface != 0,
            seed,
            out,
        };
        pool::current()?.install(|| sample(&shape, values, request))
    }));
    let text = match result {
        Ok(Ok(())) => return 0,
        Ok(Err(text)) => text,
        Err(_) => "internal error".to_string(),
    };
    if error_size > 0 {
        let length = text.len().min(error_size - 1);
        // SAFETY: the caller gives room for `error_size` characters.
        unsafe {
            error.copy_from_nonoverlapping(text.as_ptr().cast(), length);
            *error.add(length) = 0;
        }
    }
    1
}

/// # Safety
///
/// `values` must point to `count` numbers. It can be null when `count` is 0.
unsafe fn read<'a>(values: *const f64, count: usize) -> &'a [f64] {
    if count == 0 {
        return &[];
    }
    // SAFETY: see above.
    unsafe { slice::from_raw_parts(values, count) }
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

fn fill<const D: usize>(
    shape: Result<impl Shape<D>, ShapeError>,
    request: Request,
) -> Result<(), String> {
    let shape = shape.map_err(|e| e.to_string())?;
    if request.on_surface {
        shape.fill_surface_columns(request.out, request.seed);
    } else {
        shape.fill_interior_columns(request.out, request.seed);
    }
    Ok(())
}
