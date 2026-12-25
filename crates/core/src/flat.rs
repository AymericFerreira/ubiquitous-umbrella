//! Helpers for shapes with straight edges and flat faces.

use robust::{orient2d, Coord};

use crate::{
    math::{length, power_of_two},
    Uniform,
};

/// A shape is refused as flat when its thinnest side is smaller than this
/// share of its size. Rounding can give a tiny thickness to flat shapes.
pub(crate) const THINNEST: f64 = 1e-14;

/// Divides the vertices by a power of two, to bring them between -2 and 2.
/// Returns this power.
///
/// Areas and lengths then stay finite for huge vertices. A power of two adds
/// no rounding error, so points on one line stay on one line.
pub(crate) fn scale<const D: usize>(vertices: &mut [[f64; D]]) -> f64 {
    let largest = vertices
        .iter()
        .flatten()
        .fold(0.0f64, |max, v| max.max(v.abs()));
    let power = power_of_two(largest);
    for v in vertices.iter_mut().flatten() {
        *v /= power;
    }
    power
}

/// Replaces a tiny number by 0, in a shape with a size of about 1.
///
/// The exact tests multiply 3 coordinates. With smaller numbers, the result
/// could be too small for an f64. Then the tests would not be exact.
#[inline]
pub(crate) fn snap(value: f64) -> f64 {
    if value.abs() < 1e-60 {
        0.0
    } else {
        value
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

/// Returns twice the area of a triangle. It is negative when the vertices
/// turn clockwise, and 0 when they are on one line.
///
/// The sign is always right, even with rounding. Without that, a valid
/// polygon could be refused, or cut in a wrong way.
#[inline]
pub(crate) fn turn(triangle: [[f64; 2]; 3]) -> f64 {
    let [a, b, c] = triangle.map(|[x, y]| Coord { x, y });
    orient2d(a, b, c)
}

/// Tells if a point is inside closed outlines, given by all their edges.
///
/// It counts the edges below the point. An odd number means inside. The
/// result is exact. For a point exactly on an edge, the answer depends on this
/// edge only. So two triangles that share the edge never both hold the point,
/// and never both miss it.
#[inline]
pub(crate) fn surrounds(edges: impl IntoIterator<Item = [[f64; 2]; 2]>, p: [f64; 2]) -> bool {
    let mut inside = false;
    for [a, b] in edges {
        if (a[0] > p[0]) != (b[0] > p[0]) {
            let (left, right) = if a[0] > p[0] { (b, a) } else { (a, b) };
            inside ^= turn([left, right, p]) >= 0.0;
        }
    }
    inside
}

pub(crate) fn minus(p: [f64; 3], q: [f64; 3]) -> [f64; 3] {
    [p[0] - q[0], p[1] - q[1], p[2] - q[2]]
}

pub(crate) fn dot(p: [f64; 3], q: [f64; 3]) -> f64 {
    p[0] * q[0] + p[1] * q[1] + p[2] * q[2]
}

pub(crate) fn cross(p: [f64; 3], q: [f64; 3]) -> [f64; 3] {
    [
        p[1] * q[2] - p[2] * q[1],
        p[2] * q[0] - p[0] * q[2],
        p[0] * q[1] - p[1] * q[0],
    ]
}

/// Returns the area of a triangle in 3D.
pub(crate) fn triangle_area([a, b, c]: [[f64; 3]; 3]) -> f64 {
    length(cross(minus(b, a), minus(c, a))) / 2.0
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
    part_at(limits, random.unit())
}

/// Returns the part that a random number from 0 to 1 picks.
#[inline(always)]
pub(crate) fn part_at(limits: &[f64], number: f64) -> usize {
    // The last limit is exactly 1 and the number is smaller, so a part is
    // found.
    limits.partition_point(|limit| *limit <= number)
}

/// Returns `origin` plus a share of the way to each of the other vertices.
#[inline(always)]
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
    triangle: [[f64; D]; 3],
    random: &mut Uniform,
) -> [f64; D] {
    in_triangle(triangle, random.units())
}

/// Turns two random numbers into a point in a triangle.
#[inline(always)]
pub(crate) fn in_triangle<const D: usize>([a, b, c]: [[f64; D]; 3], numbers: [f64; 2]) -> [f64; D] {
    let is_outside = numbers[0] + numbers[1] > 1.0;
    let shares = numbers.map(|v| if is_outside { 1.0 - v } else { v });
    mix(a, [b, c], shares)
}

/// Returns a uniform point in a tetrahedron.
///
/// Three uniform cuts split a line of length 1 into 4 gaps. The gaps are
/// uniform among all sets of 4 shares with a sum of 1. So they are the
/// shares of the 4 vertices.
#[inline]
pub(crate) fn tetrahedron_point(tetrahedron: [[f64; 3]; 4], random: &mut Uniform) -> [f64; 3] {
    in_tetrahedron(tetrahedron, random.units())
}

/// Turns three random numbers into a point in a tetrahedron.
#[inline(always)]
pub(crate) fn in_tetrahedron([a, b, c, d]: [[f64; 3]; 4], [x, y, z]: [f64; 3]) -> [f64; 3] {
    let low = x.min(y).min(z);
    let middle = x.min(y).max(x.max(y).min(z));
    let high = x.max(y).max(z);
    mix(a, [b, c, d], [low, middle - low, high - middle])
}

/// Turns a random number into a point on a straight edge.
#[inline(always)]
pub(crate) fn on_edge<const D: usize>([from, to]: [[f64; D]; 2], number: f64) -> [f64; D] {
    mix(from, [to], [number])
}
