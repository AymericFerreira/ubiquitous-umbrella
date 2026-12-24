//! The settings sent to the shader for one request.

use bytemuck::{Pod, Zeroable};
use rand_chacha::{rand_core::SeedableRng, ChaCha8Rng};

use crate::{shapes::Values, Error};

/// The same value as in the CPU crate. The tests compare both crates, so they
/// fail if one side changes.
const SURFACE_STREAMS: u64 = 1 << 63;

/// Same layout as `Params` in the shader.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Params {
    key: [u32; 8],
    stream_low: u32,
    stream_high: u32,
    count: u32,
    /// WGSL starts a vec4 at a multiple of 16 bytes.
    padding: u32,
    limits: [u32; 4],
    third_limit: [u32; 4],
    /// For each place: the high parts, then the low parts.
    places: [[[f32; 4]; 2]; 3],
    sizes: [[f32; 4]; 5],
}

impl Params {
    pub fn new(
        values: &Values,
        surface: bool,
        count: u32,
        seed: u64,
        first_block: u64,
    ) -> Result<Self, Error> {
        check_range(values)?;
        // The blocks must not run into the streams of the surface.
        if first_block > SURFACE_STREAMS - (1 << 32) {
            return Err(Error::EndOfStream);
        }
        // Let the CPU crate's generator make the key, so it is the same.
        let seed = ChaCha8Rng::seed_from_u64(seed).get_seed();
        let mut key = [0; 8];
        for (word, bytes) in key.iter_mut().zip(seed.as_chunks::<4>().0) {
            *word = u32::from_le_bytes(*bytes);
        }
        let first_stream = first_block + if surface { SURFACE_STREAMS } else { 0 };
        let [a, b, c] = values.limits.map(whole);
        Ok(Self {
            key,
            stream_low: first_stream as u32,
            stream_high: (first_stream >> 32) as u32,
            count,
            padding: 0,
            limits: [a as u32, (a >> 32) as u32, b as u32, (b >> 32) as u32],
            third_limit: [c as u32, (c >> 32) as u32, 0, 0],
            places: values
                .places
                .map(|place| [pad(place), pad(place.map(|v| v - f64::from(v as f32)))]),
            sizes: values.sizes.map(pad),
        })
    }
}

/// The smallest 53-bit whole number that is not below the limit. The random
/// numbers are 53-bit whole numbers too, so comparing with it is exact.
pub fn whole(limit: f64) -> u64 {
    (limit * (1u64 << 53) as f64).ceil() as u64
}

fn pad([x, y, z]: [f64; 3]) -> [f32; 4] {
    [x as f32, y as f32, z as f32, 0.0]
}

/// No point may become infinite as f32.
fn check_range(values: &Values) -> Result<(), Error> {
    let largest = |rows: &[[f64; 3]]| rows.iter().flatten().fold(0.0, |m: f64, v| m.max(v.abs()));
    // A point is at most two edges away from a place.
    let reach = largest(&values.places) + 2.0 * largest(&values.sizes);
    if reach < f64::from(f32::MAX) {
        Ok(())
    } else {
        Err(Error::ShapeTooLarge)
    }
}

#[cfg(test)]
mod tests {
    use super::whole;

    /// The shader compares whole numbers where the CPU compares f64.
    #[test]
    fn whole_limits_choose_like_the_cpu() {
        let one = (1u64 << 53) as f64;
        for limit in [0.0, 1e-300, 1e-9, 0.1, 1.0 / 3.0, 0.5, 0.7, 1.0] {
            let near = whole(limit);
            for draw in near.saturating_sub(3)..(near + 3).min(1 << 53) {
                assert_eq!(draw < near, (draw as f64 / one) < limit, "{limit} {draw}");
            }
        }
    }
}
