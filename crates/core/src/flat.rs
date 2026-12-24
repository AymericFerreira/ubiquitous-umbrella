//! Helpers for shapes with straight edges and flat faces.

use crate::Uniform;

/// A shape is refused as flat when its thinnest side is smaller than this
/// share of its size. Rounding can give a tiny thickness to flat shapes.
pub(crate) const THINNEST: f64 = 1e-14;

/// Divides the vertices by a power of two, to bring them between -2 and 2.
///
/// Areas and lengths then stay finite for huge vertices. A power of two adds
/// no rounding error, so points on one line stay on one line.
pub(crate) fn scale<const D: usize>(vertices: &mut [[f64; D]]) {
    const EXPONENT: u64 = 0x7FF0_0000_0000_0000;
    let largest = vertices
        .iter()
        .flatten()
        .fold(0.0f64, |max, v| max.max(v.abs()));
    let power = f64::from_bits(largest.to_bits() & EXPONENT).max(f64::MIN_POSITIVE);
    for v in vertices.iter_mut().flatten() {
        *v /= power;
    }
}

/// Returns the longest side of the smallest box around the vertices.
pub(crate) fn extent<const D: usize>(vertices: &[[f64; D]]) -> f64 {
    (0..D).fold(0.0, |longest, axis| {
        let values = || vertices.iter().map(|v| v[axis]);
        let low = values().fold(f64::INFINITY, f64::min);
        let high = values().fold(f64::NEG_INFINITY, f64::max);
        longest.max(high - low)
    })
}

/// Returns the area of a triangle in 3D.
pub(crate) fn triangle_area([a, b, c]: [[f64; 3]; 3]) -> f64 {
    let [u, v] = [b, c].map(|p| [p[0] - a[0], p[1] - a[1], p[2] - a[2]]);
    let x = u[1] * v[2] - u[2] * v[1];
    let y = u[2] * v[0] - u[0] * v[2];
    let z = u[0] * v[1] - u[1] * v[0];
    x.hypot(y).hypot(z) / 2.0
}

/// Turns the sizes of the parts of a shape into limits for [`pick`].
/// Each limit is the share of all the parts up to this one.
pub(crate) fn to_limits(sizes: &mut [f64]) {
    let mut total = 0.0;
    for size in sizes.iter_mut() {
        total += *size;
        *size = total;
    }
    for limit in sizes {
        *limit /= total;
    }
}

/// Picks a part. Large parts are picked more often than small parts.
#[inline]
pub(crate) fn pick(limits: &[f64], random: &mut Uniform) -> usize {
    // The last limit is exactly 1 and `pick` is smaller, so a part is found.
    let pick = random.unit();
    limits.partition_point(|limit| *limit <= pick)
}

/// Returns `origin` plus a share of the way to each of the other vertices.
#[inline]
pub(crate) fn mix<const D: usize, const N: usize>(
    origin: [f64; D],
    others: [[f64; D]; N],
    shares: [f64; N],
) -> [f64; D] {
    let mut point = origin;
    for (axis, value) in point.iter_mut().enumerate() {
        // The distance between two huge vertices can overflow. Half of it
        // cannot.
        let start = origin[axis] / 2.0;
        let mut half = start;
        for (other, share) in others.iter().zip(shares) {
            half += share * (other[axis] / 2.0 - start);
        }
        *value = 2.0 * half;
    }
    point
}

/// Returns a uniform point in a triangle, like the 2D `Triangle` does.
#[inline]
pub(crate) fn triangle_point<const D: usize>(
    [a, b, c]: [[f64; D]; 3],
    random: &mut Uniform,
) -> [f64; D] {
    let (mut s, mut t) = (random.unit(), random.unit());
    if s + t > 1.0 {
        (s, t) = (1.0 - s, 1.0 - t);
    }
    mix(a, [b, c], [s, t])
}

/// Returns a uniform point on a straight edge.
#[inline]
pub(crate) fn edge_point<const D: usize>(
    [from, to]: [[f64; D]; 2],
    random: &mut Uniform,
) -> [f64; D] {
    mix(from, [to], [random.unit()])
}
