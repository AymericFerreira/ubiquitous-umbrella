//! Fills many points at once, with the same bits as one by one.
//!
//! This works for a shape whose points always use the same count of random
//! numbers. The numbers of many points are drawn first. Then a simple loop
//! computes the points, and the compiler makes it work on several points at
//! the same time.

use crate::Uniform;

/// Points computed in one loop. Their numbers fit in the fastest memory.
const BATCH: usize = 64;

/// Turns the `N` random numbers of a point into a result.
///
/// A method of the shape is enough, like `Self::inside`. It must be
/// `#[inline(always)]`, and so must all that it calls. If the compiler keeps a
/// call in the loop, the points are the same, but the loop is slow.
///
/// For a long method, the compiler keeps the call to the `Fn` trait. Then use
/// a type with its own `#[inline(always)]` method, like for the ellipsoid.
pub(crate) trait Formula<S, const N: usize, T> {
    fn compute(&self, shape: &S, numbers: [f64; N]) -> T;
}

impl<S, const N: usize, T, F: Fn(&S, [f64; N]) -> T> Formula<S, N, T> for F {
    #[inline(always)]
    fn compute(&self, shape: &S, numbers: [f64; N]) -> T {
        self(shape, numbers)
    }
}

/// Fills `out` with the next points of the stream.
pub(crate) fn fill<S, const N: usize, const D: usize>(
    shape: &S,
    random: &mut Uniform,
    out: &mut [[f64; D]],
    point: impl Formula<S, N, [f64; D]>,
) {
    let mut numbers = [[0.0; N]; BATCH];
    for out in out.chunks_mut(BATCH) {
        let numbers = &mut numbers[..out.len()];
        random.fill(numbers.as_flattened_mut());
        compute(shape, numbers, out, &point);
    }
}

/// Like [`fill`], for a shape that refuses some points. The candidate stays
/// when the number next to it is more than 0. If not, `again` makes another
/// point from the detour of this one. See [`Uniform::detour`].
pub(crate) fn fill_or_retry<S, const N: usize, const D: usize>(
    shape: &S,
    random: &mut Uniform,
    out: &mut [[f64; D]],
    candidate: impl Formula<S, N, ([f64; D], f64)>,
    again: impl Fn(&S, Uniform) -> [f64; D],
) {
    let mut numbers = [[0.0; N]; BATCH];
    let mut candidates = [([0.0; D], 0.0); BATCH];
    for out in out.chunks_mut(BATCH) {
        let count = out.len();
        let numbers = &mut numbers[..count];
        random.fill(numbers.as_flattened_mut());
        compute(shape, numbers, &mut candidates[..count], &candidate);
        for (i, (p, (point, margin))) in out.iter_mut().zip(&candidates).enumerate() {
            *p = if *margin > 0.0 {
                *point
            } else {
                // The numbers of the later points of the batch are drawn too.
                again(shape, random.detour_before(N * (count - 1 - i)))
            };
        }
    }
}

/// Runs the loop with the best instructions of this processor.
///
/// Wider instructions do not change a bit: each basic operation is rounded in
/// the same way. Only a joined multiplication and addition would change some,
/// and Rust never makes one by itself.
fn compute<S, const N: usize, T>(
    shape: &S,
    numbers: &[[f64; N]],
    out: &mut [T],
    formula: &impl Formula<S, N, T>,
) {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: the processor has AVX2.
        return unsafe { compute_avx2(shape, numbers, out, formula) };
    }
    compute_plain(shape, numbers, out, formula);
}

/// The same loop, compiled for processors with AVX2: 4 numbers at once.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn compute_avx2<S, const N: usize, T>(
    shape: &S,
    numbers: &[[f64; N]],
    out: &mut [T],
    formula: &impl Formula<S, N, T>,
) {
    compute_plain(shape, numbers, out, formula);
}

/// Uses what every processor of this kind has: 2 numbers at once on x86-64
/// and on 64-bit ARM.
#[inline(always)]
fn compute_plain<S, const N: usize, T>(
    shape: &S,
    numbers: &[[f64; N]],
    out: &mut [T],
    formula: &impl Formula<S, N, T>,
) {
    for (out, numbers) in out.iter_mut().zip(numbers) {
        *out = formula.compute(shape, *numbers);
    }
}
