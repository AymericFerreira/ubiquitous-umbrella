use ubiquitous_umbrella::Rectangle;

use crate::checks::{interiors, is_uniform, surfaces, unit_points, N};

const SIZE: [f64; 2] = [5.0, 0.8];
const CENTER: [f64; 2] = [3.0, -7.0];

fn rectangle() -> Rectangle {
    Rectangle::new(SIZE, CENTER).unwrap()
}

/// Position in the unit square.
fn unit(p: &[f64; 2]) -> [f64; 2] {
    [0, 1].map(|i| (p[i] - CENTER[i]) / SIZE[i] + 0.5)
}

/// Unrolls the outline into one line from 0 to 1.
fn unroll(p: &[f64; 2]) -> [f64; 1] {
    let [w, h] = SIZE;
    let [x, y] = unit(p);
    let on = |v: f64, side: f64| (v - side).abs() < 1e-12;
    let distance = if on(y, 0.0) {
        x * w
    } else if on(y, 1.0) {
        w + x * w
    } else if on(x, 0.0) {
        2.0 * w + y * h
    } else {
        assert!(on(x, 1.0), "{p:?} is not on the outline");
        2.0 * w + h + y * h
    };
    [distance / (2.0 * (w + h))]
}

#[test]
fn interior() {
    for points in interiors(&rectangle(), N) {
        assert!(is_uniform(&points.iter().map(unit).collect::<Vec<_>>()));
    }
}

#[test]
fn surface() {
    for points in surfaces(&rectangle(), N) {
        assert!(is_uniform(&points.iter().map(unroll).collect::<Vec<_>>()));
    }
}

#[test]
fn checks_reject_same_number_of_points_on_each_side() {
    let units: Vec<_> = unit_points()
        .iter()
        .map(|[side, t, _]| {
            let unit = match (side * 4.0) as usize {
                0 => [*t, 0.0],
                1 => [*t, 1.0],
                2 => [0.0, *t],
                _ => [1.0, *t],
            };
            unroll(&[0, 1].map(|i| CENTER[i] + SIZE[i] * (unit[i] - 0.5)))
        })
        .collect();
    assert!(!is_uniform(&units));
}
