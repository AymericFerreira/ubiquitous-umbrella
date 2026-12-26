use std::f64::consts::TAU;

use ubiquitous_umbrella::Cone;

use crate::checks::{interiors, is_uniform, surfaces, turn, unit_points, N};

const RADIUS: f64 = 2.5;
const HEIGHT: f64 = 1.5;
const CENTER: [f64; 3] = [3.0, -7.0, 11.0];

fn cone() -> Cone {
    Cone::new(RADIUS, HEIGHT, CENTER).unwrap()
}

/// (radius from 0 to 1, angle, height from 0 at the base to 1 at the tip)
fn place(p: &[f64; 3]) -> [f64; 3] {
    let [x, y, z] = [0, 1, 2].map(|i| p[i] - CENTER[i]);
    [x.hypot(y) / RADIUS, turn(x, y), z / HEIGHT + 0.5]
}

/// (volume below this height, area inside this radius in the slice, angle)
fn unit(p: &[f64; 3]) -> [f64; 3] {
    let [r, angle, level] = place(p);
    let slice = 1.0 - level;
    [1.0 - slice.powi(3), (r / slice).powi(2), angle]
}

/// Puts the base and then the side on one line, from the center of the base
/// to the tip. The angle is the second number.
fn unroll(p: &[f64; 3]) -> [f64; 2] {
    let [r, angle, level] = place(p);
    let base = RADIUS * RADIUS;
    let side = RADIUS * (RADIUS * RADIUS + HEIGHT * HEIGHT).sqrt();
    let along = if level.abs() < 1e-12 {
        base * r * r
    } else {
        assert!(
            (r + level - 1.0).abs() < 1e-12,
            "{p:?} is not on the surface"
        );
        base + side * (1.0 - r * r)
    };
    [along / (base + side), angle]
}

fn point(r: f64, angle: f64, level: f64) -> [f64; 3] {
    let (sin, cos) = (TAU * angle).sin_cos();
    [
        CENTER[0] + RADIUS * r * cos,
        CENTER[1] + RADIUS * r * sin,
        CENTER[2] + HEIGHT * (level - 0.5),
    ]
}

#[test]
fn interior() {
    for points in interiors(&cone(), N) {
        assert!(is_uniform(&points.iter().map(unit).collect::<Vec<_>>()));
    }
}

#[test]
fn surface() {
    for points in surfaces(&cone(), N) {
        assert!(is_uniform(&points.iter().map(unroll).collect::<Vec<_>>()));
    }
}

#[test]
fn checks_reject_uniform_height_in_the_interior() {
    let units: Vec<_> = unit_points()
        .iter()
        .map(|[level, area, angle]| unit(&point((1.0 - level) * area.sqrt(), *angle, *level)))
        .collect();
    assert!(!is_uniform(&units));
}

#[test]
fn checks_reject_uniform_height_on_the_side() {
    let side = HEIGHT.hypot(RADIUS) / (HEIGHT.hypot(RADIUS) + RADIUS);
    let units: Vec<_> = unit_points()
        .iter()
        .map(|[part, value, angle]| {
            unroll(&if *part < side {
                point(1.0 - value, *angle, *value)
            } else {
                point(value.sqrt(), *angle, 0.0)
            })
        })
        .collect();
    assert!(!is_uniform(&units));
}

#[test]
fn checks_reject_the_height_used_as_the_length_of_the_side() {
    let side = HEIGHT / (HEIGHT + RADIUS);
    let units: Vec<_> = unit_points()
        .iter()
        .map(|[part, value, angle]| {
            let r = value.sqrt();
            let level = if *part < side { 1.0 - r } else { 0.0 };
            unroll(&point(r, *angle, level))
        })
        .collect();
    assert!(!is_uniform(&units));
}
