use ubiquitous_umbrella::Triangle3D;

use crate::checks::{interiors, is_uniform, surfaces, unit_points, N};

const VERTICES: [[f64; 3]; 3] = [[3.0, -7.0, 11.0], [8.0, -6.0, 12.5], [4.0, -4.5, 9.0]];

fn triangle() -> Triangle3D {
    Triangle3D::new(VERTICES).unwrap()
}

fn minus(p: [f64; 3], q: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| p[i] - q[i])
}

fn dot(p: [f64; 3], q: [f64; 3]) -> f64 {
    p[0] * q[0] + p[1] * q[1] + p[2] * q[2]
}

/// (area between the first vertex and this point, position across)
fn unit(p: &[f64; 3]) -> [f64; 2] {
    let [a, b, c] = VERTICES;
    let (ab, ac, ap) = (minus(b, a), minus(c, a), minus(*p, a));
    // Solves ap = s * ab + t * ac.
    let (bb, bc, cc) = (dot(ab, ab), dot(ab, ac), dot(ac, ac));
    let (pb, pc) = (dot(ap, ab), dot(ap, ac));
    let scale = bb * cc - bc * bc;
    let s = (pb * cc - pc * bc) / scale;
    let t = (pc * bb - pb * bc) / scale;
    let away = [0, 1, 2].map(|i| ap[i] - s * ab[i] - t * ac[i]);
    assert!(
        dot(away, away).sqrt() < 1e-12,
        "{p:?} is not in the plane of the triangle"
    );
    [(s + t).powi(2), t / (s + t)]
}

/// Unrolls the outline into one line from 0 to 1.
fn unroll(p: &[f64; 3]) -> [f64; 1] {
    let mut before = 0.0;
    let mut place = None;
    for i in 0..3 {
        let edge = minus(VERTICES[(i + 1) % 3], VERTICES[i]);
        let to_point = minus(*p, VERTICES[i]);
        let length = dot(edge, edge).sqrt();
        let share = dot(edge, to_point) / (length * length);
        let away = [0, 1, 2].map(|k| to_point[k] - share * edge[k]);
        if dot(away, away).sqrt() < 1e-12 && (-1e-12..1.0 + 1e-12).contains(&share) {
            place = Some(before + share * length);
        }
        before += length;
    }
    [place.expect("the point is on an edge") / before]
}

fn point(s: f64, t: f64) -> [f64; 3] {
    let [a, b, c] = VERTICES;
    [0, 1, 2].map(|i| a[i] + s * (b[i] - a[i]) + t * (c[i] - a[i]))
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
fn checks_reject_second_share_taken_from_what_is_left() {
    let units: Vec<_> = unit_points()
        .iter()
        .map(|[s, t, _]| unit(&point(*s, (1.0 - s) * t)))
        .collect();
    assert!(!is_uniform(&units));
}

#[test]
fn checks_reject_same_number_of_points_on_each_edge() {
    let units: Vec<_> = unit_points()
        .iter()
        .map(|[edge, t, _]| {
            unroll(&match (edge * 3.0) as usize {
                0 => point(*t, 0.0),
                1 => point(1.0 - t, *t),
                _ => point(0.0, 1.0 - t),
            })
        })
        .collect();
    assert!(!is_uniform(&units));
}
