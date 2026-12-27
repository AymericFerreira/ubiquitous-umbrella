//! Sine, cosine, cube root and length for the numbers that the shapes need.
//!
//! The functions of the standard library accept any number, and call the
//! math library of the system. These ones are about 2 times faster. They use
//! only basic operations, which every system rounds in the same way.

use std::f64::consts::TAU;

/// Returns the sine and the cosine of a part of a full turn.
///
/// `part` goes from 0 to 1. For example, 0.25 is a quarter of a turn. The
/// error is below 1e-15.
#[inline(always)]
pub(crate) fn sin_cos_turn(part: f64) -> (f64, f64) {
    // Adding this number rounds to a whole number, and leaves it in the
    // lowest bits.
    const ROUND: f64 = 6_755_399_441_055_744.0; // 1.5 * 2^52
    let rounded = 4.0 * part + ROUND;
    let quarter = rounded.to_bits();

    // What is left is at most an eighth of a turn. This subtraction is exact.
    let x = (part - 0.25 * (rounded - ROUND)) * TAU;
    let z = x * x;
    // These polynomials are the ones of FreeBSD's msun.
    let sin = 1.589_690_995_211_55e-10;
    let sin = -2.505_076_025_340_686_3e-8 + z * sin;
    let sin = 2.755_731_370_707_006_8e-6 + z * sin;
    let sin = -1.984_126_982_985_795e-4 + z * sin;
    let sin = 8.333_333_333_322_49e-3 + z * sin;
    let sin = -1.666_666_666_666_663_2e-1 + z * sin;
    let sin = x + x * z * sin;
    let cos = -1.135_964_755_778_819_5e-11;
    let cos = 2.087_572_321_298_175e-9 + z * cos;
    let cos = -2.755_731_435_139_066_3e-7 + z * cos;
    let cos = 2.480_158_728_947_673e-5 + z * cos;
    let cos = -1.388_888_888_887_411e-3 + z * cos;
    let cos = 4.166_666_666_666_66e-2 + z * cos;
    let cos = 1.0 - 0.5 * z + z * z * cos;

    // Each quarter of a turn swaps the two and changes a sign. The quarter is
    // random, so an `if` here would often make the processor guess wrong.
    let (sin, cos) = (sin.to_bits(), cos.to_bits());
    let swap = (sin ^ cos) & (quarter & 1).wrapping_neg();
    let sin_sign = ((quarter >> 1) & 1) << 63;
    let cos_sign = ((quarter.wrapping_add(1) >> 1) & 1) << 63;
    (
        f64::from_bits(sin ^ swap ^ sin_sign),
        f64::from_bits(cos ^ swap ^ cos_sign),
    )
}

/// Returns the cube root of a number from -1 to 1.
///
/// The result is never outside -1 to 1. The relative error is below 1e-15.
#[inline(always)]
pub(crate) fn cube_root(x: f64) -> f64 {
    let size = x.abs();
    // This looks for y = 1 / ∛size, because it needs no slow division.
    // Dividing the bits by 3 divides the exponent by 3: right within 4 %.
    let mut y = f64::from_bits(0x553e_f0ff_289d_d796 - size.to_bits() / 3);
    // Then size * y³ is 1 - error, and y / ∛(1 - error) is the exact answer.
    // These are the first terms of its series. Two rounds are enough.
    for _ in 0..2 {
        let error = 1.0 - size * y * y * y;
        y += y * error * (1.0 / 3.0 + error * (2.0 / 9.0 + error * (14.0 / 81.0)));
    }
    (size * y * y).min(1.0).copysign(x)
}

/// Returns the length of a vector.
///
/// It is right for huge and tiny vectors too. The squares of their parts
/// would be too large or too small for an f64, so all the parts are first
/// divided by a power of two, which adds no rounding error.
///
/// An infinite part gives an infinite length.
pub(crate) fn length<const D: usize>(vector: [f64; D]) -> f64 {
    let largest = vector.iter().fold(0.0f64, |max, v| max.max(v.abs()));
    if largest.is_infinite() {
        return largest;
    }
    let power = power_of_two(largest);
    let sum = vector.iter().fold(0.0, |sum, v| {
        let v = v / power;
        sum + v * v
    });
    power * sum.sqrt()
}

/// Returns the largest power of two that is not above a positive number. For
/// the smallest numbers and for 0, it returns `f64::MIN_POSITIVE`.
pub(crate) fn power_of_two(x: f64) -> f64 {
    const EXPONENT: u64 = 0x7FF0_0000_0000_0000;
    f64::from_bits(x.to_bits() & EXPONENT).max(f64::MIN_POSITIVE)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers from 0 to 1: even steps, and steps close to 0 and to 1.
    fn numbers() -> impl Iterator<Item = f64> {
        let even = (0..1_000_000).map(|i| i as f64 / 1e6);
        let near_ends = (1..=53).flat_map(|i| {
            let small = 0.5f64.powi(i);
            [small, 1.0 - small]
        });
        even.chain(near_ends)
    }

    #[test]
    fn sines_and_cosines_are_right() {
        for part in numbers() {
            let (sin, cos) = sin_cos_turn(part);
            // An eighth of a turn at most, so TAU adds almost no error.
            let quarter = (4.0 * part).round();
            let (s, c) = ((part - quarter / 4.0) * TAU).sin_cos();
            let (s, c) = [(s, c), (c, -s), (-s, -c), (-c, s)][quarter as usize % 4];
            assert!((sin - s).abs() < 4e-16, "sine of {part}: {sin}, not {s}");
            assert!((cos - c).abs() < 4e-16, "cosine of {part}: {cos}, not {c}");
            assert!(sin.abs() <= 1.0 && cos.abs() <= 1.0);
        }
    }

    #[test]
    fn cube_roots_are_right() {
        assert_eq!(cube_root(0.0), 0.0);
        assert_eq!(cube_root(1.0), 1.0);
        for x in numbers() {
            let root = cube_root(x);
            assert!((root - x.cbrt()).abs() <= 1e-15 * root, "{x}: {root}");
            assert!(root <= 1.0);
            assert_eq!(cube_root(-x), -root);
        }
    }

    #[test]
    fn lengths_are_right() {
        assert_eq!(length([0.0, -0.0, 0.0]), 0.0);
        assert_eq!(length([-3.0, 4.0]), 5.0);
        assert_eq!(length([1.0, f64::INFINITY]), f64::INFINITY);
        // Too long for an f64.
        assert_eq!(length([f64::MAX; 2]), f64::INFINITY);
        // The smallest numbers have few digits, but whole results are exact.
        let least = f64::from_bits(1);
        assert_eq!(length([3.0 * least, 4.0 * least]), 5.0 * least);
        for size in [1.0, 1.7e308, 1e200, 1e-200, 1e-300, f64::MIN_POSITIVE] {
            for x in numbers().step_by(1000) {
                let (a, b) = (0.7 * size * x, -0.7 * size * (1.0 - x));
                let expected = a.hypot(b);
                assert!((length([a, b]) - expected).abs() <= 1e-15 * expected);
                assert_eq!(length([a, 0.0, 0.0]), a);
            }
        }
    }
}
