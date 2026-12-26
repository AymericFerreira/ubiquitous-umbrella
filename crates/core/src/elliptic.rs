//! The length of a part of an ellipse, for even points on an ellipsoid.
//!
//! The speed along the curve is √(x² cos² t + y² sin² t). Its integral over t
//! has no simple formula: this is an elliptic integral of the second kind.

use std::f64::consts::{PI, TAU};

use crate::{even::solve, math::sin_cos_turn};

/// Returns the integral over a quarter of a turn.
///
/// It repeats two means of x and y until they are equal. The number of right
/// digits doubles each time.
pub(crate) fn quarter(x: f64, y: f64) -> f64 {
    let (mut a, mut b) = (x.max(y), x.min(y));
    if b == 0.0 {
        return a;
    }
    let mut sum = (a * a + b * b) / 2.0;
    let mut power = 0.5;
    while a - b > 1e-8 * a {
        let half = (a - b) / 2.0;
        (a, b) = ((a + b) / 2.0, (a * b).sqrt());
        power *= 2.0;
        sum -= power * half * half;
    }
    PI * sum / (a + b)
}

/// Returns the integral from 0 to an angle, given by its sine and cosine. The
/// angle is at most a quarter of a turn.
fn part(x: f64, y: f64, sin: f64, cos: f64) -> f64 {
    // Carlson's formula. With s = sin t, this is
    // s * x * RF(...) + s³ * (y² - x²) / 3 * RD(...), divided by x.
    let ratio = y / x * (y / x);
    let (p, square) = (cos * cos, sin * sin);
    let q = p + ratio * square;
    let second = square * (ratio - 1.0) / 3.0 * second_kind(p, q, 1.0);
    x * sin * (first_kind(p, q, 1.0) + second)
}

/// Returns the angle where the integral is this share of a quarter. The angle
/// is a part of a full turn.
pub(crate) fn angle(x: f64, y: f64, share: f64) -> f64 {
    // The formula divides by the speed at the start. When it is the smaller
    // one, start from the other end.
    if x < y {
        return 0.25 - angle(y, x, 1.0 - share);
    }
    let goal = share * quarter(x, y);
    solve(0.0, 0.25, share / 4.0, |t| {
        let (sin, cos) = sin_cos_turn(t);
        let (along_x, along_y) = (x * cos, y * sin);
        let speed = (along_x * along_x + along_y * along_y).sqrt();
        (part(x, y, sin, cos) - goal, TAU * speed)
    })
}

/// Carlson's RF: half the integral of 1 / √((t+x)(t+y)(t+z)) from 0 on.
fn first_kind(mut x: f64, mut y: f64, mut z: f64) -> f64 {
    loop {
        let mean = (x + y + z) / 3.0;
        let [p, q, r] = [x, y, z].map(|v| 1.0 - v / mean);
        if p.abs().max(q.abs()).max(r.abs()) < 3e-3 {
            let (e2, e3) = (p * q - r * r, p * q * r);
            let series = 1.0 - e2 / 10.0 + e3 / 14.0 + e2 * e2 / 24.0 - 3.0 * e2 * e3 / 44.0;
            return series / mean.sqrt();
        }
        let step = shift(x, y, z);
        [x, y, z] = [x, y, z].map(|v| (v + step) / 4.0);
    }
}

/// Carlson's RD: 3/2 of the integral of 1 / √((t+x)(t+y)(t+z)³) from 0 on.
fn second_kind(mut x: f64, mut y: f64, mut z: f64) -> f64 {
    let (mut sum, mut power) = (0.0, 1.0);
    loop {
        let mean = (x + y + 3.0 * z) / 5.0;
        let [p, q, r] = [x, y, z].map(|v| 1.0 - v / mean);
        if p.abs().max(q.abs()).max(r.abs()) < 2e-3 {
            let (pq, rr) = (p * q, r * r);
            let (e2, e3) = (pq - 6.0 * rr, (3.0 * pq - 8.0 * rr) * r);
            let (e4, e5) = (3.0 * (pq - rr) * rr, pq * rr * r);
            let series = 1.0 - 3.0 * e2 / 14.0 + e3 / 6.0 + 9.0 * e2 * e2 / 88.0
                - 3.0 * e4 / 22.0
                - 9.0 * e2 * e3 / 52.0
                + 3.0 * e5 / 26.0;
            return 3.0 * sum + power * series / (mean * mean.sqrt());
        }
        let step = shift(x, y, z);
        sum += power / (z.sqrt() * (z + step));
        power /= 4.0;
        [x, y, z] = [x, y, z].map(|v| (v + step) / 4.0);
    }
}

fn shift(x: f64, y: f64, z: f64) -> f64 {
    let [x, y, z] = [x, y, z].map(f64::sqrt);
    x * y + y * z + z * x
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The integral with many small steps. It is slow, but simple.
    fn slow(x: f64, y: f64, to: f64) -> f64 {
        const STEPS: u32 = 200_000;
        let step = to / f64::from(STEPS);
        let speed = |t: f64| (x * t.cos()).hypot(y * t.sin());
        (0..STEPS)
            .map(|i| step * speed((f64::from(i) + 0.5) * step))
            .sum()
    }

    #[test]
    fn integrals_match_small_steps() {
        for (x, y) in [(1.0, 1.0), (3.0, 1.0), (1.0, 3.0), (1.0, 0.01), (0.02, 5.0)] {
            let whole = slow(x, y, PI / 2.0);
            assert!((quarter(x, y) - whole).abs() < 1e-9 * whole, "{x} {y}");
            for share in [0.0, 0.01, 0.3, 0.5, 0.77, 0.999, 1.0] {
                let found = slow(x, y, TAU * angle(x, y, share)) / whole;
                assert!((found - share).abs() < 1e-9, "{x} {y} {share}: {found}");
            }
        }
    }

    #[test]
    fn flat_circles_work() {
        assert_eq!(quarter(1.0, 0.0), 1.0);
        // The speed is cos t, so the integral is sin t.
        assert!((angle(1.0, 0.0, 0.5) - 1.0 / 12.0).abs() < 1e-12);
        assert!((angle(0.0, 1.0, 0.5) - 1.0 / 6.0).abs() < 1e-12);
    }
}
