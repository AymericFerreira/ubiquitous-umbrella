use std::f64::consts::TAU;

use ubiquitous_umbrella::Disk;

use crate::checks::{interiors, is_uniform, surfaces, turn, unit_points, N};

const RADIUS: f64 = 2.5;
const CENTER: [f64; 2] = [3.0, -7.0];

/// (area inside this radius, angle)
fn disk_units(points: &[[f64; 2]], radius: f64, center: [f64; 2]) -> Vec<[f64; 2]> {
    points
        .iter()
        .map(|p| {
            let (x, y) = (p[0] - center[0], p[1] - center[1]);
            [(x * x + y * y) / (radius * radius), turn(x, y)]
        })
        .collect()
}

#[test]
fn interior() {
    for points in interiors(&Disk::new(RADIUS, CENTER).unwrap(), N) {
        assert!(is_uniform(&disk_units(&points, RADIUS, CENTER)));
    }
}

#[test]
fn surface() {
    for points in surfaces(&Disk::new(RADIUS, CENTER).unwrap(), N) {
        let units = disk_units(&points, RADIUS, CENTER);
        assert!(units.iter().all(|u| (u[0] - 1.0).abs() < 1e-12));
        assert!(is_uniform(
            &units.iter().map(|u| [u[1]]).collect::<Vec<_>>()
        ));
    }
}

#[test]
fn checks_reject_radius_inside_the_root() {
    let points: Vec<_> = unit_points()
        .iter()
        .map(|[a, b, _]| {
            let r = (RADIUS * a).sqrt();
            [r * (TAU * b).cos(), r * (TAU * b).sin()]
        })
        .collect();
    assert!(!is_uniform(&disk_units(&points, RADIUS, [0.0; 2])));
}
