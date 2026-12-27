//! Makes points in a web page. All the math is in the `ubiquitous-umbrella`
//! crate.
//!
//! There are no threads here. Rayon then does all the work on the calling
//! thread, so the points are the same, only slower.

mod shapes;

use js_sys::Float32Array;
use wasm_bindgen::prelude::*;

pub use shapes::{check, sample};

/// Returns `n` points as packed coordinates: x, y, (z,) x, y, (z,) ...
///
/// `shape` is the lowercase name of a shape. `parameters` are the arguments of
/// its Python constructor, in one flat list. `n` and `seed` are normal
/// JavaScript numbers, so the seed goes up to 2^53 - 1.
#[wasm_bindgen(js_name = samplePoints)]
pub fn sample_points(
    shape: &str,
    parameters: &[f64],
    surface: bool,
    n: f64,
    seed: f64,
) -> Result<Float32Array, JsError> {
    let coordinates = sample(shape, parameters, surface, n, seed).map_err(|e| JsError::new(&e))?;
    // Copying in small pieces needs much less memory than a second full list.
    const PIECE: usize = 4096;
    let packed = Float32Array::new_with_length(coordinates.len() as u32);
    let mut piece = [0.0f32; PIECE];
    for (index, from) in coordinates.chunks(PIECE).enumerate() {
        let to = &mut piece[..from.len()];
        for (to, from) in to.iter_mut().zip(from) {
            *to = *from as f32;
        }
        if to.iter().any(|v| !v.is_finite()) {
            return Err(JsError::new("the shape is too large to show"));
        }
        let start = (index * PIECE) as u32;
        packed
            .subarray(start, start + from.len() as u32)
            .copy_from(to);
    }
    Ok(packed)
}

/// Tells if points are uniform, see [`check`]. `points` are packed
/// coordinates: x, y, (z,) x, y, (z,) ...
#[wasm_bindgen(js_name = checkPoints)]
pub fn check_js(
    shape: &str,
    parameters: &[f64],
    surface: bool,
    points: &[f64],
) -> Result<Vec<f64>, JsError> {
    check(shape, parameters, surface, points).map_err(|e| JsError::new(&e))
}
