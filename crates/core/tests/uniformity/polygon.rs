use ubiquitous_umbrella::{Polygon, Shape};

use crate::checks::{is_uniform, unit_points, N};

/// Two of the vertices point into the polygon.
const VERTICES: [[f64; 2]; 6] = [
    [3.0, -7.0],
    [8.0, -6.5],
    [6.0, -5.5],
    [7.5, -2.0],
    [5.0, -4.0],
    [2.0, -3.0],
];

/// A band that turns around several times.
fn spiral() -> Vec<[f64; 2]> {
    let at = |step: usize, shift: f64| {
        let (sin, cos) = (step as f64 * 0.3).sin_cos();
        let r = 1.0 + 0.1 * step as f64 + shift;
        [3.0 + r * cos, -7.0 + r * sin]
    };
    let outside = (0..60).map(|step| at(step, 0.5));
    let inside = (0..60).rev().map(|step| at(step, 0.0));
    outside.chain(inside).collect()
}

fn edges(vertices: &[[f64; 2]]) -> impl Iterator<Item = [[f64; 2]; 2]> + '_ {
    (0..vertices.len()).map(|i| [vertices[i], vertices[(i + 1) % vertices.len()]])
}

/// Area of the part of the polygon on the left of `x`. It adds the areas
/// between each edge and the x axis. Those outside the polygon cancel out.
fn area_left_of(x: f64, vertices: &[[f64; 2]]) -> f64 {
    let sum: f64 = edges(vertices)
        .map(|[p, q]| {
            let height = |x: f64| p[1] + (x - p[0]) / (q[0] - p[0]) * (q[1] - p[1]);
            let (from, to) = (p[0].min(x), q[0].min(x));
            if from == to {
                0.0
            } else {
                (to - from) * (height(from) + height(to)) / 2.0
            }
        })
        .sum();
    sum.abs()
}

/// (area on the left of this point, position in the vertical slice)
///
/// It does not use triangles, so it cannot repeat an error of the sampler.
fn unit(p: &[f64; 2], vertices: &[[f64; 2]]) -> [f64; 2] {
    let [x, y] = *p;
    let mut crossings: Vec<_> = edges(vertices)
        .filter(|[p, q]| (p[0] <= x) != (q[0] <= x))
        .map(|[p, q]| p[1] + (x - p[0]) / (q[0] - p[0]) * (q[1] - p[1]))
        .collect();
    crossings.sort_by(f64::total_cmp);
    let (mut below, mut total) = (0.0, 0.0);
    let mut inside = false;
    for pair in crossings.chunks(2) {
        let [low, high] = [pair[0], pair[1]];
        inside |= low - 1e-9 <= y && y <= high + 1e-9;
        below += y.clamp(low, high) - low;
        total += high - low;
    }
    assert!(inside, "{p:?} is outside");
    [
        area_left_of(x, vertices) / area_left_of(f64::INFINITY, vertices),
        below / total,
    ]
}

/// Unrolls the outline into one line from 0 to 1.
fn unroll(p: &[f64; 2], vertices: &[[f64; 2]]) -> [f64; 1] {
    let mut before = 0.0;
    let mut place = None;
    for [from, to] in edges(vertices) {
        let edge = [to[0] - from[0], to[1] - from[1]];
        let to_point = [p[0] - from[0], p[1] - from[1]];
        let length = edge[0].hypot(edge[1]);
        let along = (edge[0] * to_point[0] + edge[1] * to_point[1]) / length;
        let across = (edge[0] * to_point[1] - edge[1] * to_point[0]) / length;
        if across.abs() < 1e-12 && (-1e-12..=length + 1e-12).contains(&along) {
            place = Some(before + along);
        }
        before += length;
    }
    [place.expect("the point is on an edge") / before]
}

fn check(vertices: &[[f64; 2]]) {
    let polygon = Polygon::new(vertices).unwrap();
    let interior = polygon.sample_interior(N, 1);
    let units: Vec<_> = interior.iter().map(|p| unit(p, vertices)).collect();
    assert!(is_uniform(&units));
    let surface = polygon.sample_surface(N, 1);
    let units: Vec<_> = surface.iter().map(|p| unroll(p, vertices)).collect();
    assert!(is_uniform(&units));
}

#[test]
fn interior_and_surface() {
    check(&VERTICES);
}

#[test]
fn vertices_can_turn_clockwise() {
    let mut vertices = VERTICES;
    vertices.reverse();
    check(&vertices);
}

#[test]
fn many_vertices() {
    check(&spiral());
}

#[test]
fn checks_reject_same_number_of_points_in_each_triangle() {
    let triangles = [[0, 1, 2], [2, 3, 4], [0, 2, 4], [0, 4, 5]];
    let units: Vec<_> = unit_points()
        .iter()
        .map(|[triangle, s, t]| {
            let triangle = triangles[(triangle * 4.0).min(3.0) as usize];
            let [a, b, c] = triangle.map(|i| VERTICES[i]);
            let (s, t) = if s + t > 1.0 {
                (1.0 - s, 1.0 - t)
            } else {
                (*s, *t)
            };
            let p = [0, 1].map(|i| a[i] + s * (b[i] - a[i]) + t * (c[i] - a[i]));
            unit(&p, &VERTICES)
        })
        .collect();
    assert!(!is_uniform(&units));
}

#[test]
fn checks_reject_same_number_of_points_on_each_edge() {
    let units: Vec<_> = unit_points()
        .iter()
        .map(|[edge, t, _]| {
            let i = (edge * 6.0).min(5.0) as usize;
            let (from, to) = (VERTICES[i], VERTICES[(i + 1) % 6]);
            let p = [0, 1].map(|k| from[k] + t * (to[k] - from[k]));
            unroll(&p, &VERTICES)
        })
        .collect();
    assert!(!is_uniform(&units));
}
