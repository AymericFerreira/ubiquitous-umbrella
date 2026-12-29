//! The mean stretch of an ellipsoid, for its surface area.
//!
//! This uses the symmetric integrals of Carlson. They need only basic
//! operations, and each round makes the error about 4000 times smaller. The
//! formulas are in the Digital Library of Mathematical Functions, sections
//! 19.21, 19.33 and 19.36: <https://dlmf.nist.gov/19>.

/// Returns the mean of √(ax² + by² + cz²) over the unit sphere.
///
/// The three numbers must be from 0 to 1, and the largest one must be 1. The
/// relative error is about 1e-15.
pub(crate) fn mean_factor([a, b, c]: [f64; 3]) -> f64 {
    let low = a.min(b).min(c);
    let middle = a.min(b).max(a.max(b).min(c));
    // Only one axis counts then. The mean of |z| over the sphere is 1/2.
    if middle < 1e-40 {
        return 0.5;
    }
    // With the middle number in the last place, no term is negative. So no
    // digits are lost.
    let (first, second) = integrals(low, 1.0, middle);
    let spread = (1.0 - middle) * (middle - low);
    (middle * first + spread / 3.0 * second + (low / middle).sqrt()) / 2.0
}

/// Returns Carlson's R_F(x, y, z) and R_D(x, y, z). At most one of the numbers
/// can be 0, and not z.
///
/// Each round brings the three numbers 4 times closer to each other. When they
/// are almost equal, the first terms of a series are enough.
fn integrals(mut x: f64, mut y: f64, mut z: f64) -> (f64, f64) {
    let mut sum = 0.0;
    let mut share = 1.0;
    loop {
        let mean = (x + y + z) / 3.0;
        let largest_gap = (x - mean).abs().max((y - mean).abs()).max((z - mean).abs());
        if largest_gap < 1e-3 * mean {
            break;
        }
        let (root_x, root_y, root_z) = (x.sqrt(), y.sqrt(), z.sqrt());
        let step = root_x * root_y + root_y * root_z + root_z * root_x;
        sum += share / (root_z * (z + step));
        share /= 4.0;
        (x, y, z) = ((x + step) / 4.0, (y + step) / 4.0, (z + step) / 4.0);
    }

    let mean = (x + y + z) / 3.0;
    let [p, q] = [x, y].map(|v| 1.0 - v / mean);
    let r = -p - q;
    let (e2, e3) = (p * q - r * r, p * q * r);
    let series = 1.0 - e2 / 10.0 + e3 / 14.0 + e2 * e2 / 24.0 - 3.0 * e2 * e3 / 44.0;
    let first = series / mean.sqrt();

    // The last number counts 3 times in the second integral.
    let mean = (x + y + 3.0 * z) / 5.0;
    let [p, q] = [x, y].map(|v| 1.0 - v / mean);
    let r = -(p + q) / 3.0;
    let e2 = p * q - 6.0 * r * r;
    let e3 = (3.0 * p * q - 8.0 * r * r) * r;
    let e4 = 3.0 * (p * q - r * r) * r * r;
    let e5 = p * q * r * r * r;
    let series = 1.0 - 3.0 * e2 / 14.0 + e3 / 6.0 + 9.0 * e2 * e2 / 88.0
        - 3.0 * e4 / 22.0
        - 9.0 * e2 * e3 / 52.0
        + 3.0 * e5 / 26.0;
    (first, 3.0 * sum + share * series / (mean * mean.sqrt()))
}
