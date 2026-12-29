//! Finds where a function changes its sign.

use super::interval::{larger, smaller};

/// The steps before the search only halves. Halving alone always ends.
const MOST_GOOD_STEPS: usize = 60;

/// Returns the place between `ends` where the function changes its sign.
///
/// The values at the two ends must have different signs, and the function must
/// only go up or only go down. The search stops when the value is at most
/// `near_zero`, or when there is no other number to try.
///
/// This is the method of Chandrupatla. It follows a curve through the last 3
/// places when it is safe, and else it takes the middle. The change of sign
/// always stays between the two best places.
#[inline]
pub(super) fn crossing(
    mut f: impl FnMut(f64) -> f64,
    ends: [f64; 2],
    values: [f64; 2],
    near_zero: f64,
) -> f64 {
    let ([mut b, mut a], [mut f_b, mut f_a]) = (ends, values);
    let smallest_step = f64::EPSILON * larger(ends[0].abs(), ends[1].abs());
    // The first step follows a straight line.
    let mut share = f_a / (f_a - f_b);
    let mut steps = 0;
    loop {
        let (best, f_best) = if f_a.abs() < f_b.abs() {
            (a, f_a)
        } else {
            (b, f_b)
        };
        let width = (b - a).abs();
        if f_best.abs() <= near_zero || width <= smallest_step {
            return best;
        }
        // Each step moves away from the ends a little. Then one of the ends
        // comes close, and the search can stop.
        let margin = smaller(0.5 * smallest_step / width, 0.5);
        share = if share > margin {
            smaller(share, 1.0 - margin)
        } else {
            margin
        };
        // Rounding must not move it out of the cell.
        let x = smaller(larger(a + share * (b - a), ends[0]), ends[1]);
        if x == a || x == b {
            return best;
        }
        let f_x = f(x);
        let (c, f_c);
        if (f_x < 0.0) == (f_a < 0.0) {
            (c, f_c) = (a, f_a);
        } else {
            (c, f_c) = (b, f_b);
            (b, f_b) = (a, f_a);
        }
        (a, f_a) = (x, f_x);
        steps += 1;
        let xi = (a - b) / (c - b);
        let phi = (f_a - f_b) / (f_c - f_b);
        let is_safe = phi * phi < xi && (1.0 - phi) * (1.0 - phi) < 1.0 - xi;
        share = if is_safe && steps < MOST_GOOD_STEPS {
            f_a / (f_b - f_a) * f_c / (f_b - f_c)
                + (c - a) / (b - a) * f_a / (f_c - f_a) * f_b / (f_c - f_b)
        } else {
            0.5
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn it_finds_the_crossing_in_a_few_steps() {
        let count = Cell::new(0);
        let functions: [(&dyn Fn(f64) -> f64, f64); 6] = [
            (&|x| x - 0.3, 0.3),
            (&|x| x * x * x - 0.001, 0.1),
            (&|x| 0.25 - x * x, 0.5),
            (&|x| if x < 0.7 { -1.0 } else { 1.0 }, 0.7),
            (&|x| if x < 0.7 { -1e-9 } else { 1e9 }, 0.7),
            (&|x| (x - 0.2) * (x - 0.2) * (x - 0.2) * 1e-30, 0.2),
        ];
        for (f, expected) in functions {
            let f = |x: f64| {
                count.set(count.get() + 1);
                f(x)
            };
            let found = crossing(f, [0.0, 1.0], [f(0.0), f(1.0)], 0.0);
            assert!((found - expected).abs() < 1e-9, "{found}, not {expected}");
            assert!(count.replace(0) < 150);
        }
    }

    #[test]
    fn it_ends_for_strange_functions() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let found = crossing(|_| bad, [-1.0, 1.0], [-1.0, 1.0], 0.0);
            assert!((-1.0..=1.0).contains(&found));
        }
    }
}
