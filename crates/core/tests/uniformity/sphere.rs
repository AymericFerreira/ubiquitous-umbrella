use std::f64::consts::{PI, TAU};

use ubiquitous_umbrella::Sphere;

use crate::checks::{interiors, is_uniform, surfaces, turn, unit_points, N};

const RADIUS: f64 = 2.5;
const CENTER: [f64; 3] = [3.0, -7.0, 11.0];

/// (volume inside this radius, height, angle)
fn ball_units(points: &[[f64; 3]], radius: f64, center: [f64; 3]) -> Vec<[f64; 3]> {
    points
        .iter()
        .map(|p| {
            let [x, y, z] = [0, 1, 2].map(|i| p[i] - center[i]);
            let r = (x * x + y * y + z * z).sqrt();
            [(r / radius).powi(3), (z / r + 1.0) / 2.0, turn(x, y)]
        })
        .collect()
}

fn without_radius(units: Vec<[f64; 3]>) -> Vec<[f64; 2]> {
    units
        .into_iter()
        .map(|[_, height, angle]| [height, angle])
        .collect()
}

#[test]
fn interior() {
    for points in interiors(&Sphere::new(RADIUS, CENTER).unwrap(), N) {
        assert!(is_uniform(&ball_units(&points, RADIUS, CENTER)));
    }
}

#[test]
fn surface() {
    for points in surfaces(&Sphere::new(RADIUS, CENTER).unwrap(), N) {
        let units = ball_units(&points, RADIUS, CENTER);
        assert!(units.iter().all(|u| (u[0] - 1.0).abs() < 1e-12));
        assert!(is_uniform(&without_radius(units)));
    }
}

#[test]
fn checks_reject_uniform_polar_angle() {
    let points: Vec<_> = unit_points()
        .iter()
        .map(|[a, b, _]| {
            let (polar, angle) = (PI * a, TAU * b);
            [
                polar.sin() * angle.cos(),
                polar.sin() * angle.sin(),
                polar.cos(),
            ]
        })
        .collect();
    assert!(!is_uniform(&without_radius(ball_units(
        &points, 1.0, [0.0; 3]
    ))));
}
