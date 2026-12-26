use ubiquitous_umbrella::Tetrahedron;

use crate::checks::{interiors, is_uniform, surfaces, unit_points, N};

pub const VERTICES: [[f64; 3]; 4] = [
    [3.0, -7.0, 11.0],
    [8.0, -6.0, 11.5],
    [4.0, -4.5, 10.0],
    [3.5, -6.0, 12.0],
];

fn tetrahedron() -> Tetrahedron {
    Tetrahedron::new(VERTICES).unwrap()
}

fn minus(p: [f64; 3], q: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| p[i] - q[i])
}

fn cross(p: [f64; 3], q: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        p[j] * q[k] - p[k] * q[j]
    })
}

fn dot(p: [f64; 3], q: [f64; 3]) -> f64 {
    p[0] * q[0] + p[1] * q[1] + p[2] * q[2]
}

/// Share of each vertex in the point. The 4 shares have a sum of 1.
fn shares(p: &[f64; 3]) -> [f64; 4] {
    let [a, b, c, d] = VERTICES;
    let [ab, ac, ad, ap] = [b, c, d, *p].map(|v| minus(v, a));
    let volume = dot(ab, cross(ac, ad));
    let s = dot(ap, cross(ac, ad)) / volume;
    let t = dot(ab, cross(ap, ad)) / volume;
    let u = dot(ab, cross(ac, ap)) / volume;
    [1.0 - s - t - u, s, t, u]
}

/// (volume between the first vertex and this point, then the position in the
/// slice: area between its first vertex and this point, position across)
pub fn unit(p: &[f64; 3]) -> [f64; 3] {
    let [_, s, t, u] = shares(p);
    let slice = s + t + u;
    [slice.powi(3), ((t + u) / slice).powi(2), u / (t + u)]
}

/// Puts the 4 faces side by side in the unit square. Each face is as wide as
/// its share of the surface.
pub fn unroll(p: &[f64; 3]) -> [f64; 2] {
    let shares = shares(p);
    let mut before = 0.0;
    let mut place = None;
    for face in 0..4 {
        let [i, j, k] = [1, 2, 3].map(|step| (face + step) % 4);
        let normal = cross(
            minus(VERTICES[j], VERTICES[i]),
            minus(VERTICES[k], VERTICES[i]),
        );
        let area = dot(normal, normal).sqrt();
        if shares[face].abs() < 1e-12 {
            let slice = shares[j] + shares[k];
            place = Some((before + area * slice.powi(2), shares[k] / slice));
        }
        before += area;
    }
    let (along, across) = place.expect("the point is on a face");
    [along / before, across]
}

/// Builds a point from the shares of the vertices.
fn from_shares(shares: [f64; 4]) -> [f64; 3] {
    [0, 1, 2].map(|i| (0..4).map(|v| shares[v] * VERTICES[v][i]).sum())
}

#[test]
fn interior() {
    for points in interiors(&tetrahedron(), N) {
        let units: Vec<_> = points.iter().map(unit).collect();
        assert!(units
            .iter()
            .flatten()
            .all(|v| (-1e-9..1.0 + 1e-9).contains(v)));
        assert!(is_uniform(&units));
    }
}

#[test]
fn surface() {
    for points in surfaces(&tetrahedron(), N) {
        let units: Vec<_> = points.iter().map(unroll).collect();
        assert!(units
            .iter()
            .flatten()
            .all(|v| (-1e-9..1.0 + 1e-9).contains(v)));
        assert!(is_uniform(&units));
    }
}

#[test]
fn checks_reject_random_shares_divided_by_their_sum() {
    let more = unit_points().into_iter().rev();
    let units: Vec<_> = unit_points()
        .iter()
        .zip(more)
        .map(|([a, b, c], [d, _, _])| {
            let sum = a + b + c + d;
            unit(&from_shares([a, b, c, &d].map(|v| v / sum)))
        })
        .collect();
    assert!(!is_uniform(&units));
}

#[test]
fn checks_reject_same_number_of_points_on_each_face() {
    let units: Vec<_> = unit_points()
        .iter()
        .map(|[face, s, t]| {
            let face = (face * 4.0).min(3.0) as usize;
            let (s, t) = if s + t > 1.0 {
                (1.0 - s, 1.0 - t)
            } else {
                (*s, *t)
            };
            let mut shares = [0.0; 4];
            shares[(face + 1) % 4] = 1.0 - s - t;
            shares[(face + 2) % 4] = s;
            shares[(face + 3) % 4] = t;
            unroll(&from_shares(shares))
        })
        .collect();
    assert!(!is_uniform(&units));
}
