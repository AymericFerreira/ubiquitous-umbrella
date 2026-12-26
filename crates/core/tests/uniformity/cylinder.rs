use std::f64::consts::TAU;

use ubiquitous_umbrella::Cylinder;

use crate::checks::{interiors, is_uniform, surfaces, turn, unit_points, N};

const RADIUS: f64 = 2.5;
const HEIGHT: f64 = 1.5;
const CENTER: [f64; 3] = [3.0, -7.0, 11.0];

fn cylinder() -> Cylinder {
    Cylinder::new(RADIUS, HEIGHT, CENTER).unwrap()
}

/// (area inside this radius, angle, height)
fn unit(p: &[f64; 3]) -> [f64; 3] {
    let [x, y, z] = [0, 1, 2].map(|i| p[i] - CENTER[i]);
    [
        (x * x + y * y) / (RADIUS * RADIUS),
        turn(x, y),
        z / HEIGHT + 0.5,
    ]
}

/// Puts the bottom, the top and the side one after the other. Each part is as
/// long as its share of the surface. The angle is the second number.
fn unroll(p: &[f64; 3]) -> [f64; 2] {
    let [area, angle, level] = unit(p);
    let on = |v: f64, limit: f64| (v - limit).abs() < 1e-12;
    let end = RADIUS / 2.0; // area of one end, divided by 2πr
    let along = if on(level, 0.0) {
        end * area
    } else if on(level, 1.0) {
        end + end * area
    } else {
        assert!(on(area, 1.0), "{p:?} is not on the surface");
        2.0 * end + HEIGHT * level
    };
    [along / (2.0 * end + HEIGHT), angle]
}

#[test]
fn interior() {
    for points in interiors(&cylinder(), N) {
        assert!(is_uniform(&points.iter().map(unit).collect::<Vec<_>>()));
    }
}

#[test]
fn surface() {
    for points in surfaces(&cylinder(), N) {
        assert!(is_uniform(&points.iter().map(unroll).collect::<Vec<_>>()));
    }
}

#[test]
fn checks_reject_surface_without_the_ends() {
    let units: Vec<_> = unit_points()
        .iter()
        .map(|[angle, level, _]| {
            let (sin, cos) = (TAU * angle).sin_cos();
            unroll(&[
                CENTER[0] + RADIUS * cos,
                CENTER[1] + RADIUS * sin,
                CENTER[2] + HEIGHT * (level - 0.5),
            ])
        })
        .collect();
    assert!(!is_uniform(&units));
}
