//! Roots of polynomials with a low degree, with basic operations only.

/// The highest degree: a line can cross a torus 4 times.
const DEGREE: usize = 4;

/// The places where a polynomial changes its sign.
#[derive(Clone, Copy, Default)]
pub(super) struct Roots {
    values: [f64; DEGREE],
    count: usize,
}

impl Roots {
    pub fn push(&mut self, value: f64) {
        self.values[self.count] = value;
        self.count += 1;
    }

    pub fn as_slice(&self) -> &[f64] {
        &self.values[..self.count]
    }
}

fn value(factors: &[f64], x: f64) -> f64 {
    factors.iter().rev().fold(0.0, |sum, f| sum * x + f)
}

/// Finds where a polynomial changes its sign between two numbers, in order.
///
/// `factors[i]` belongs to x^i. Between two places where the slope changes its
/// sign, there is at most one root. So the roots of the slope come first.
pub(super) fn sign_changes(factors: &[f64], low: f64, high: f64) -> Roots {
    let mut found = Roots::default();
    let degree = factors.len() - 1;
    if degree == 0 {
        return found;
    }
    let mut slope = [0.0; DEGREE];
    for i in 1..=degree {
        slope[i - 1] = i as f64 * factors[i];
    }
    let turns = sign_changes(&slope[..degree], low, high);
    let mut from = low;
    for to in turns.as_slice().iter().copied().chain([high]) {
        if (value(factors, from) < 0.0) != (value(factors, to) < 0.0) {
            found.push(solve(from, to, |x| value(factors, x)));
        }
        from = to;
    }
    found
}

/// Finds where a function changes its sign. It must have other signs at the
/// two ends.
///
/// This is the Illinois method: it draws a line between the two ends, and it
/// takes a half step when one end stays for too long.
pub(super) fn solve(mut a: f64, mut b: f64, f: impl Fn(f64) -> f64) -> f64 {
    let (mut fa, mut fb) = (f(a), f(b));
    let mut side = 0;
    for step in 0..200 {
        if fa == 0.0 {
            return a;
        }
        if fb == 0.0 {
            return b;
        }
        let middle = a + (b - a) / 2.0;
        if middle == a || middle == b {
            break;
        }
        // Sometimes the lines are slow, and half steps always work.
        let guess = a + (b - a) * (fa / (fa - fb));
        let is_between = (a < guess && guess < b) || (b < guess && guess < a);
        let x = if step % 8 == 7 || !is_between {
            middle
        } else {
            guess
        };
        let fx = f(x);
        if (fx < 0.0) == (fa < 0.0) {
            (a, fa) = (x, fx);
            if side == 1 {
                fb /= 2.0;
            }
            side = 1;
        } else {
            (b, fb) = (x, fx);
            if side == 2 {
                fa /= 2.0;
            }
            side = 2;
        }
        if (b - a).abs() <= 1e-16 * (a.abs() + b.abs()) {
            break;
        }
    }
    if fa.abs() < fb.abs() {
        a
    } else {
        b
    }
}

/// Finds the place of the largest value between two numbers, when there is
/// only one hill.
pub(super) fn top(mut a: f64, mut b: f64, f: impl Fn(f64) -> f64) -> f64 {
    const GOLDEN: f64 = 0.618_033_988_749_894_9;
    let mut c = b - GOLDEN * (b - a);
    let mut d = a + GOLDEN * (b - a);
    let (mut fc, mut fd) = (f(c), f(d));
    // Each step keeps 62 %. The top is flat, so more steps show nothing new.
    for _ in 0..45 {
        if fc > fd {
            b = d;
            (d, fd) = (c, fc);
            c = b - GOLDEN * (b - a);
            fc = f(c);
        } else {
            a = c;
            (c, fc) = (d, fd);
            d = a + GOLDEN * (b - a);
            fd = f(d);
        }
    }
    a + (b - a) / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roots_are_found_in_order() {
        // (x + 2) (x - 0.5) (x - 1) (x - 3)
        let factors = [-3.0, 8.5, -4.0, -2.5, 1.0];
        let roots = sign_changes(&factors, -10.0, 10.0);
        let expected = [-2.0, 0.5, 1.0, 3.0];
        assert_eq!(roots.as_slice().len(), 4);
        for (root, expected) in roots.as_slice().iter().zip(expected) {
            assert!((root - expected).abs() < 1e-14, "{root}");
        }
        assert_eq!(sign_changes(&factors, 0.0, 2.0).as_slice().len(), 2);
    }

    #[test]
    fn a_touch_is_not_a_change() {
        // (x - 1)^2 + a little
        assert!(sign_changes(&[1.0 + 1e-9, -2.0, 1.0], -9.0, 9.0)
            .as_slice()
            .is_empty());
    }
}
