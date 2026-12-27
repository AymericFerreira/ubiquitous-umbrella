//! Numbers that are only known between two bounds.
//!
//! The bounds are rounded outward. So they hold the exact result, and also the
//! result that an `f64` gives. When a sum or a product is exact, its bounds are
//! exact too. This matters: many surfaces are exactly on the side of a cell.

use std::f64::consts::TAU;

use crate::math::sin_cos_turn;

/// The error of [`sin_cos`], for angles up to [`LARGEST_ANGLE`]. By hand, it
/// is at most 1.5e-15: 0.3e-15 when full turns are removed, 0.7e-15 for the
/// change to turns, and 0.4e-15 for the polynomials.
pub(super) const SIN_ERROR: f64 = 3e-15;
pub(super) const LARGEST_ANGLE: f64 = 1e8;

/// Adding this number and taking it away again rounds to a whole number.
const ROUND: f64 = 6_755_399_441_055_744.0; // 1.5 * 2^52

/// Returns the sine and the cosine of an angle in radians.
#[inline]
pub(super) fn sin_cos(x: f64) -> (f64, f64) {
    // A full turn in two parts. The first one has only 26 bits, so its
    // products with whole numbers up to 2^27 are exact.
    const TURN: f64 = f64::from_bits(TAU.to_bits() & !((1 << 27) - 1));
    const REST: f64 = (TAU - TURN) + 2.449_293_598_294_706_4e-16;
    let turns = (x * (1.0 / TAU) + ROUND) - ROUND;
    sin_cos_turn(((x - turns * TURN) - turns * REST) * (1.0 / TAU))
}

/// Added to margins, because a tiny result can lose all its digits. Processors
/// are slow with numbers below 1e-308, so this one is much larger.
const TINY: f64 = 1e-280;

#[inline]
pub(super) fn smaller(a: f64, b: f64) -> f64 {
    if a <= b {
        a
    } else {
        b
    }
}

#[inline]
pub(super) fn larger(a: f64, b: f64) -> f64 {
    if a >= b {
        a
    } else {
        b
    }
}

/// Returns a rounded result and what rounding took away. Only the sign of the
/// second number counts. It is not a number when nothing is known.
type Rounded = (f64, f64);

#[inline]
fn sum(a: f64, b: f64) -> Rounded {
    let sum = a + b;
    let part = sum - a;
    (sum, (a - (sum - part)) + (b - part))
}

#[inline]
fn product(a: f64, b: f64) -> Rounded {
    if a == 0.0 || b == 0.0 {
        // An infinite bound stands for numbers without a limit, and 0 times
        // each of them is 0.
        return (0.0, 0.0);
    }
    let product = a * b;
    // The product of two numbers with few digits is exact.
    let zeros = |v: f64| (v.to_bits() | 1 << 52).trailing_zeros();
    let is_exact = zeros(a) + zeros(b) >= 53 && product.is_normal();
    (product, if is_exact { 0.0 } else { f64::NAN })
}

#[inline]
fn quotient(a: f64, b: f64) -> Rounded {
    (a / b, if a == 0.0 { 0.0 } else { f64::NAN })
}

#[inline]
fn down((value, rest): Rounded) -> f64 {
    if rest >= 0.0 {
        value
    } else {
        value.next_down()
    }
}

#[inline]
fn up((value, rest): Rounded) -> f64 {
    if rest <= 0.0 {
        value
    } else {
        value.next_up()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Interval {
    pub low: f64,
    pub high: f64,
}

impl Interval {
    pub const ALL: Self = Self {
        low: f64::NEG_INFINITY,
        high: f64::INFINITY,
    };
    pub const ZERO: Self = Self::point(0.0);

    pub const fn new(low: f64, high: f64) -> Self {
        Self { low, high }
    }

    pub const fn point(value: f64) -> Self {
        Self::new(value, value)
    }

    /// Without this, a bound that is not a number could look like a proof.
    #[inline]
    fn checked(low: f64, high: f64) -> Self {
        if low <= high {
            Self { low, high }
        } else {
            Self::ALL
        }
    }

    pub fn is_finite(self) -> bool {
        self.low > f64::NEG_INFINITY && self.high < f64::INFINITY
    }

    pub fn holds(self, value: f64) -> bool {
        self.low <= value && value <= self.high
    }

    /// The largest distance from 0.
    #[inline]
    pub fn most(self) -> f64 {
        larger(self.high, -self.low)
    }

    /// The smallest distance from 0.
    #[inline]
    pub fn least(self) -> f64 {
        larger(larger(self.low, -self.high), 0.0)
    }

    #[inline]
    pub fn hull(self, other: Self) -> Self {
        Self::new(smaller(self.low, other.low), larger(self.high, other.high))
    }

    /// Returns the common part, or nothing when there is none.
    #[inline]
    pub fn common(self, other: Self) -> Option<Self> {
        let low = larger(self.low, other.low);
        let high = smaller(self.high, other.high);
        (low <= high).then_some(Self { low, high })
    }

    #[inline]
    pub fn neg(self) -> Self {
        Self::new(-self.high, -self.low)
    }

    #[inline]
    pub fn add(self, other: Self) -> Self {
        Self::checked(
            down(sum(self.low, other.low)),
            up(sum(self.high, other.high)),
        )
    }

    #[inline]
    pub fn sub(self, other: Self) -> Self {
        self.add(other.neg())
    }

    #[inline]
    pub fn mul(self, other: Self) -> Self {
        // Most of the time a sign is known, and then two products are enough.
        let (a, b) = (self, other);
        if a.low >= 0.0 {
            return Self::checked(
                down(product(if b.low >= 0.0 { a.low } else { a.high }, b.low)),
                up(product(if b.high >= 0.0 { a.high } else { a.low }, b.high)),
            );
        }
        if a.high <= 0.0 {
            return a.neg().mul(b).neg();
        }
        if b.low >= 0.0 || b.high <= 0.0 {
            return b.mul(a);
        }
        let all = [
            (a.low, b.low),
            (a.low, b.high),
            (a.high, b.low),
            (a.high, b.high),
        ]
        .map(|(a, b)| product(a, b));
        let low = all.map(down).into_iter().fold(f64::INFINITY, smaller);
        let high = all.map(up).into_iter().fold(f64::NEG_INFINITY, larger);
        Self::checked(low, high)
    }

    /// Like [`Interval::add`], but faster and a little wider. Slopes do not
    /// need exact bounds.
    #[inline]
    pub fn add_fast(self, other: Self) -> Self {
        // Many slopes are 0, and 0 must stay exact.
        if self == Self::ZERO {
            return other;
        }
        if other == Self::ZERO {
            return self;
        }
        Self::widened(self.low + other.low, self.high + other.high)
    }

    /// Like [`Interval::mul`], but faster and a little wider.
    #[inline]
    pub fn mul_fast(self, other: Self) -> Self {
        if self == Self::ZERO || other == Self::ZERO {
            return Self::ZERO;
        }
        let (a, b) = (self, other);
        let [p, q, r, s] = [
            a.low * b.low,
            a.low * b.high,
            a.high * b.low,
            a.high * b.high,
        ];
        // With an infinite bound, a product can be no number at all. Then a
        // comparison could keep the wrong one.
        if (p + q + r + s).is_nan() {
            return self.mul(other);
        }
        Self::widened(
            smaller(smaller(p, q), smaller(r, s)),
            larger(larger(p, q), larger(r, s)),
        )
    }

    /// Moves two rounded bounds outward by more than their rounding error.
    #[inline]
    fn widened(low: f64, high: f64) -> Self {
        let margin = |v: f64| v.abs() * f64::EPSILON + TINY;
        Self::checked(low - margin(low), high + margin(high))
    }

    #[inline]
    pub fn square(self) -> Self {
        let (low, high) = (self.least(), self.most());
        Self::checked(down(product(low, low)), up(product(high, high)))
    }

    /// Divides by numbers that can be 0 only at the lower bound. A number
    /// above 0 divided by 0 is infinite here, like for an `f64`. Returns
    /// nothing when the result can be anything.
    #[inline]
    pub fn div(self, other: Self) -> Option<Self> {
        let (a, b) = (self, other);
        if b.low > 0.0 || b.high < 0.0 {
            let all = [
                (a.low, b.low),
                (a.low, b.high),
                (a.high, b.low),
                (a.high, b.high),
            ]
            .map(|(a, b)| quotient(a, b));
            let low = all.map(down).into_iter().fold(f64::INFINITY, smaller);
            let high = all.map(up).into_iter().fold(f64::NEG_INFINITY, larger);
            let is_known = all.iter().all(|(value, _)| !value.is_nan());
            return (is_known && low <= high).then_some(Self { low, high });
        }
        if b.low == 0.0 && b.high > 0.0 && b.high < f64::INFINITY {
            if a.low > 0.0 {
                return Some(Self::new(down(quotient(a.low, b.high)), f64::INFINITY));
            }
            if a.high < 0.0 {
                return Some(Self::new(f64::NEG_INFINITY, up(quotient(a.high, b.high))));
            }
        }
        None
    }

    /// The square root of numbers that are not below 0.
    #[inline]
    pub fn sqrt(self) -> Self {
        let root = |value: f64| {
            let root = value.sqrt();
            let is_exact = value == 0.0
                || (down(product(root, root)) == value && up(product(root, root)) == value);
            (root, if is_exact { 0.0 } else { f64::NAN })
        };
        Self::checked(down(root(self.low)), up(root(self.high)))
    }

    #[inline]
    pub fn abs(self) -> Self {
        Self::new(self.least(), self.most())
    }

    #[inline]
    pub fn min(self, other: Self) -> Self {
        Self::new(smaller(self.low, other.low), smaller(self.high, other.high))
    }

    #[inline]
    pub fn max(self, other: Self) -> Self {
        Self::new(larger(self.low, other.low), larger(self.high, other.high))
    }

    /// The sines and the cosines of angles up to [`LARGEST_ANGLE`].
    pub fn sin_cos(self) -> (Self, Self) {
        // The angles in turns, a little wider than the rounding errors.
        let error = 1e-15 * (1.0 + self.most());
        let from = self.low * (1.0 / TAU) - error;
        let to = self.high * (1.0 / TAU) + error;
        // Tells if a place of the turn is reached.
        let reaches = |place: f64| {
            let rounded = ((from - place) + ROUND) - ROUND;
            let next = if rounded < from - place {
                rounded + 1.0
            } else {
                rounded
            };
            next <= to - place
        };
        let (sin_low, cos_low) = sin_cos(self.low);
        let (sin_high, cos_high) = sin_cos(self.high);
        // Between its lowest and highest places, a sine only goes up or down.
        let bounds = |a: f64, b: f64, top: f64, bottom: f64| {
            let low = if reaches(bottom) {
                -1.0
            } else {
                larger(smaller(a, b) - SIN_ERROR, -1.0)
            };
            let high = if reaches(top) {
                1.0
            } else {
                smaller(larger(a, b) + SIN_ERROR, 1.0)
            };
            Self::new(low, high)
        };
        (
            bounds(sin_low, sin_high, 0.25, 0.75),
            bounds(cos_low, cos_high, 0.0, 0.5),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Uniform;

    #[test]
    fn sines_are_right_for_all_angles() {
        let mut random = Uniform::new(1, 0);
        let mut worst = 0.0f64;
        for i in 0..2_000_000 {
            let size = 10f64.powi(i % 10 - 1);
            let x = random.range(-size, size);
            let (sin, cos) = sin_cos(x);
            // The standard library is right to the last digit or so.
            worst = worst.max((sin - x.sin()).abs()).max((cos - x.cos()).abs());
            assert!(sin.abs() <= 1.0 && cos.abs() <= 1.0);
        }
        assert!(worst < SIN_ERROR / 2.0, "{worst}");
    }

    #[test]
    fn exact_results_have_exact_bounds() {
        let point = Interval::point;
        assert_eq!(point(0.5).sub(point(0.5)), Interval::ZERO);
        assert_eq!(point(1.5).mul(point(-2.0)), point(-3.0));
        assert_eq!(point(1.5).square(), point(2.25));
        assert_eq!(point(2.25).sqrt(), point(1.5));
        assert_eq!(Interval::new(-1.0, 2.0).square(), Interval::new(0.0, 4.0));
        for wide in [
            point(0.1).add(point(0.2)),
            point(0.1).square(),
            point(2.0).sqrt(),
        ] {
            assert!(wide.low < wide.high);
        }
    }

    /// Multiplies two whole numbers to find which side of the rounded result
    /// is right.
    #[test]
    fn bounds_hold_the_exact_result() {
        let mut random = Uniform::new(2, 0);
        for _ in 0..100_000 {
            let [a, b] = [0; 2].map(|_| (random.unit() * (1u64 << 53) as f64) as i64 - (1 << 52));
            let is_between = |interval: Interval, exact: i128| {
                // The bounds are whole numbers, because they are so large.
                interval.low as i128 <= exact && exact <= interval.high as i128
            };
            let [p, q] = [a, b].map(|v| Interval::point(v as f64));
            assert!(is_between(p.mul(q), a as i128 * b as i128));
            assert!(is_between(p.square(), a as i128 * a as i128));
            let shifted = Interval::point(b as f64 * 1024.0);
            assert!(is_between(p.add(shifted), a as i128 + b as i128 * 1024));
        }
    }

    #[test]
    fn a_missing_bound_is_never_a_proof() {
        let wide = Interval::ALL;
        assert_eq!(wide.sub(wide), Interval::ALL);
        assert_eq!(wide.mul(Interval::ZERO), Interval::ZERO);
        assert_eq!(Interval::point(1.0).div(Interval::new(-1.0, 1.0)), None);
        assert_eq!(Interval::ZERO.div(Interval::new(0.0, 1.0)), None);
        assert_eq!(wide.div(wide), None);
        let pole = Interval::point(1.0).div(Interval::new(0.0, 1.0)).unwrap();
        assert!(pole.low <= 1.0 && pole.low > 0.9 && pole.high == f64::INFINITY);
    }
}
