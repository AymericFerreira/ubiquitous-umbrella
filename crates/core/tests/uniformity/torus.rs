use std::f64::consts::{PI, TAU};

use ubiquitous_umbrella::Torus;

use crate::checks::{interiors, is_uniform, surfaces, turn, unit_points, N};

const MAJOR: f64 = 2.5;
const MINOR: f64 = 1.5;
const CENTER: [f64; 3] = [3.0, -7.0, 11.0];

/// (volume inside this tube radius, volume or area before this tube angle,
/// angle around the ring)
///
/// A small piece of the ring at the tube angle t has a length in proportion
/// to major + r cos(t). The sum of these lengths up to t is
/// major * t + r sin(t).
fn unit(p: &[f64; 3], major: f64, minor: f64) -> [f64; 3] {
    let [x, y, z] = [0, 1, 2].map(|i| p[i] - CENTER[i]);
    let out = x.hypot(y) - major;
    let r = out.hypot(z);
    let tube = z.atan2(out);
    [
        (r / minor).powi(2),
        (tube + r / major * tube.sin() + PI) / TAU,
        turn(x, y),
    ]
}

fn check(major: f64, minor: f64) {
    let torus = Torus::new(major, minor, CENTER).unwrap();
    for interior in interiors(&torus, N) {
        let units: Vec<_> = interior.iter().map(|p| unit(p, major, minor)).collect();
        assert!(is_uniform(&units));
    }
    for surface in surfaces(&torus, N) {
        let units: Vec<_> = surface.iter().map(|p| unit(p, major, minor)).collect();
        assert!(units.iter().all(|u| (u[0] - 1.0).abs() < 1e-12));
        assert!(is_uniform(&without_radius(units)));
    }
}

fn without_radius(units: Vec<[f64; 3]>) -> Vec<[f64; 2]> {
    units
        .into_iter()
        .map(|[_, tube, ring]| [tube, ring])
        .collect()
}

/// The wrong formula: all the tube angles get the same number of points.
fn uniform_tube_angle(r: f64, tube: f64, ring: f64) -> [f64; 3] {
    let (sin, cos) = (TAU * tube).sin_cos();
    let (ring_sin, ring_cos) = (TAU * ring).sin_cos();
    let distance = MAJOR + r * cos;
    unit(
        &[
            CENTER[0] + distance * ring_cos,
            CENTER[1] + distance * ring_sin,
            CENTER[2] + r * sin,
        ],
        MAJOR,
        MINOR,
    )
}

#[test]
fn interior_and_surface() {
    check(MAJOR, MINOR);
}

#[test]
fn tube_that_touches_itself_in_the_center() {
    check(MAJOR, MAJOR);
}

#[test]
fn checks_reject_uniform_tube_angle_in_the_interior() {
    let units: Vec<_> = unit_points()
        .iter()
        .map(|[r, tube, ring]| uniform_tube_angle(MINOR * r.sqrt(), *tube, *ring))
        .collect();
    assert!(!is_uniform(&units));
}

#[test]
fn checks_reject_uniform_tube_angle_on_the_surface() {
    let units: Vec<_> = unit_points()
        .iter()
        .map(|[tube, ring, _]| uniform_tube_angle(MINOR, *tube, *ring))
        .collect();
    assert!(!is_uniform(&without_radius(units)));
}
