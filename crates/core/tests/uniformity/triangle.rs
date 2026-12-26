use ubiquitous_umbrella::Triangle;

use crate::checks::{interiors, is_uniform, surfaces, unit_points, N};

const VERTICES: [[f64; 2]; 3] = [[3.0, -7.0], [8.0, -6.0], [4.0, -4.5]];

fn triangle() -> Triangle {
    Triangle::new(VERTICES).unwrap()
}

fn minus(p: [f64; 2], q: [f64; 2]) -> [f64; 2] {
    [p[0] - q[0], p[1] - q[1]]
}

fn cross(p: [f64; 2], q: [f64; 2]) -> f64 {
    p[0] * q[1] - p[1] * q[0]
}

/// (area between the first vertex and this point, position across)
fn unit(p: &[f64; 2]) -> [f64; 2] {
    let [a, b, c] = VERTICES;
    let (ab, ac, ap) = (minus(b, a), minus(c, a), minus(*p, a));
    let s = cross(ap, ac) / cross(ab, ac);
    let t = cross(ab, ap) / cross(ab, ac);
    [(s + t).powi(2), t / (s + t)]
}

/// Unrolls the outline into one line from 0 to 1.
fn unroll(p: &[f64; 2]) -> [f64; 1] {
    let mut before = 0.0;
    let mut place = None;
    for i in 0..3 {
        let edge = minus(VERTICES[(i + 1) % 3], VERTICES[i]);
        let to_point = minus(*p, VERTICES[i]);
        let length = edge[0].hypot(edge[1]);
        if (cross(edge, to_point) / length).abs() < 1e-12 {
            place = Some(before + to_point[0].hypot(to_point[1]));
        }
        before += length;
    }
    [place.expect("the point is on an edge") / before]
}

#[test]
fn interior() {
    for points in interiors(&triangle(), N) {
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
    for points in surfaces(&triangle(), N) {
        assert!(is_uniform(&points.iter().map(unroll).collect::<Vec<_>>()));
    }
}

#[test]
fn checks_reject_one_random_number_per_axis() {
    let [a, b, c] = VERTICES;
    let units: Vec<_> = unit_points()
        .iter()
        .map(|[s, t, _]| {
            let (s, t) = if s + t >= 1.0 {
                (1.0 - s, 1.0 - t)
            } else {
                (*s, *t)
            };
            unit(&[a[0] + s * (b[0] - a[0]), a[1] + t * (c[1] - a[1])])
        })
        .collect();
    assert!(!is_uniform(&units));
}

#[test]
fn checks_reject_same_number_of_points_on_each_edge() {
    let units: Vec<_> = unit_points()
        .iter()
        .map(|[edge, t, _]| {
            let i = (edge * 3.0).min(2.0) as usize;
            let (from, to) = (VERTICES[i], VERTICES[(i + 1) % 3]);
            unroll(&[0, 1].map(|k| from[k] + t * (to[k] - from[k])))
        })
        .collect();
    assert!(!is_uniform(&units));
}
