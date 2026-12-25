//! Fills many points at once, with the same bits as one by one.
//!
//! This works for a shape whose points always use the same count of random
//! numbers. The numbers of many points are drawn first. Then a simple loop
//! computes the points, and the compiler makes it work on several points at
//! the same time.

use crate::Uniform;

/// Points computed in one loop. Their numbers fit in the fastest memory.
const BATCH: usize = 64;

/// Fills `out` with the next points of the stream. `point` turns the `N`
/// random numbers of a point into the point.
///
/// `point` must be `#[inline(always)]`, with all that it calls. If not, it
/// gives the same points, but slowly.
pub(crate) fn fill<const N: usize, const D: usize>(
    random: &mut Uniform,
    out: &mut [[f64; D]],
    point: impl Fn([f64; N]) -> [f64; D],
) {
    let mut numbers = [[0.0; N]; BATCH];
    for out in out.chunks_mut(BATCH) {
        let numbers = &mut numbers[..out.len()];
        random.fill(numbers.as_flattened_mut());
        compute(numbers, out, &point);
    }
}

/// Like [`fill`], for a shape that refuses some points. `candidate` also tells
/// if the point stays. If not, `again` makes another one from the detour of
/// this point. See [`Uniform::detour`].
pub(crate) fn fill_or_retry<const N: usize, const D: usize>(
    random: &mut Uniform,
    out: &mut [[f64; D]],
    candidate: impl Fn([f64; N]) -> ([f64; D], bool),
    again: impl Fn(Uniform) -> [f64; D],
) {
    let mut numbers = [[0.0; N]; BATCH];
    let mut candidates = [([0.0; D], false); BATCH];
    for out in out.chunks_mut(BATCH) {
        let count = out.len();
        let numbers = &mut numbers[..count];
        random.fill(numbers.as_flattened_mut());
        compute(numbers, &mut candidates[..count], &candidate);
        for (i, (p, (point, stays))) in out.iter_mut().zip(&candidates).enumerate() {
            *p = if *stays {
                *point
            } else {
                // The numbers of the later points of the batch are drawn too.
                again(random.detour_before(N * (count - 1 - i)))
            };
        }
    }
}

/// Runs the loop with the best instructions of this processor.
///
/// Wider instructions do not change a bit: each basic operation is rounded in
/// the same way. Only a joined multiplication and addition would change some,
/// and Rust never makes one by itself.
fn compute<const N: usize, T>(numbers: &[[f64; N]], out: &mut [T], point: &impl Fn([f64; N]) -> T) {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: the processor has AVX2.
        return unsafe { compute_avx2(numbers, out, point) };
    }
    compute_plain(numbers, out, point);
}

/// The same loop, compiled for processors with AVX2: 4 numbers at once.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn compute_avx2<const N: usize, T>(
    numbers: &[[f64; N]],
    out: &mut [T],
    point: &impl Fn([f64; N]) -> T,
) {
    compute_plain(numbers, out, point);
}

/// Uses what every processor of this kind has: 2 numbers at once on x86-64
/// and on 64-bit ARM.
#[inline(always)]
fn compute_plain<const N: usize, T>(
    numbers: &[[f64; N]],
    out: &mut [T],
    point: &impl Fn([f64; N]) -> T,
) {
    for (out, numbers) in out.iter_mut().zip(numbers) {
        *out = point(*numbers);
    }
}
