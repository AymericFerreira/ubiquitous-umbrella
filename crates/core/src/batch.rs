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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        math::{cube_root, sin_cos_turn},
        Capsule, Cone, Cuboid, Cylinder, Disk, Ellipsoid, Mesh, Polygon, Rectangle, Shape, Sphere,
        Tetrahedron, Torus, Triangle, Triangle3D,
    };

    /// Many points at once must have the bits of the points made one by one,
    /// and leave the random stream at the same place.
    fn check<const D: usize>(shape: &impl Shape<D>) {
        let [mut one, mut many] = [(); 2].map(|()| Uniform::new(3, 4));
        for count in [1, 0, 2, 63, 64, 65, 200, 1000] {
            for surface in [false, true] {
                let mut out = vec![[0.0; D]; count];
                if surface {
                    shape.surface_points(&mut many, &mut out);
                } else {
                    shape.interior_points(&mut many, &mut out);
                }
                for p in out {
                    let expected = if surface {
                        shape.surface_point(&mut one)
                    } else {
                        shape.interior_point(&mut one)
                    };
                    assert_eq!(p.map(f64::to_bits), expected.map(f64::to_bits));
                }
            }
        }
        assert_eq!(one.unit(), many.unit());
    }

    #[test]
    fn many_points_are_the_same_as_one_by_one() {
        let corners = [
            [0.1, 0.2, 0.3],
            [3.3, 0.7, -0.4],
            [1.9, 5.1, 0.6],
            [0.7, 1.1, 7.7],
        ];
        let [a, b, c, _] = corners;
        let flat = [a, b, c].map(|[x, y, _]| [x, y]);
        let center = [0.1, -20.3, 3.7];
        check(&Disk::new(1.7, [0.1, -20.3]).unwrap());
        check(&Rectangle::new([1.7, 0.3], [0.1, -20.3]).unwrap());
        check(&Triangle::new(flat).unwrap());
        check(&Polygon::new(&flat).unwrap());
        check(&Sphere::new(1.7, center).unwrap());
        check(&Cuboid::new([1.7, 0.3, 11.0], center).unwrap());
        check(&Cylinder::new(1.7, 0.9, center).unwrap());
        check(&Cone::new(1.7, 0.9, center).unwrap());
        check(&Capsule::new(1.7, 0.9, center).unwrap());
        check(&Ellipsoid::new([3.0, 1.0, 0.1], center).unwrap());
        check(&Torus::new(1.7, 0.9, center).unwrap());
        check(&Tetrahedron::new(corners).unwrap());
        check(&Triangle3D::new([a, b, c]).unwrap());
        check(&Mesh::convex_hull(&corners).unwrap());
    }

    /// This compares the instructions of this processor with those that every
    /// processor has.
    #[test]
    fn wide_instructions_do_not_change_the_bits() {
        let formula = |shift: &f64, [a, b]: [f64; 2]| {
            let (sin, cos) = sin_cos_turn(a);
            let r = (1.0 - b * b).sqrt() * cube_root(b);
            [shift + r * sin, shift - r * cos, a / (b + 0.1)]
        };
        let mut numbers = [[0.0; 2]; 1001];
        Uniform::new(1, 0).fill(numbers.as_flattened_mut());
        let [mut best, mut plain] = [[[0.0; 3]; 1001]; 2];
        compute(&0.3, &numbers, &mut best, &formula);
        compute_plain(&0.3, &numbers, &mut plain, &formula);
        assert_eq!(
            best.map(|p| p.map(f64::to_bits)),
            plain.map(|p| p.map(f64::to_bits))
        );
    }
}
