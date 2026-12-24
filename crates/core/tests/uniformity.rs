//! Each test turns the points back into numbers that must fill the unit cube
//! evenly. It then checks each axis alone and all axes together.
//! Seeds are fixed, so the results never change between runs.

use std::f64::consts::{PI, TAU};

use ubiquitous_umbrella::{Disk, Shape, Sphere};

const N: usize = 200_000;
const RADIUS: f64 = 2.5;
const CENTER_2D: [f64; 2] = [3.0, -7.0];
const CENTER_3D: [f64; 3] = [3.0, -7.0, 11.0];

/// Kolmogorov-Smirnov test: the largest gap to a uniform law, times √n.
/// A correct sampler goes over 1.95 about once in 1000 seeds.
fn ks(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let n = values.len() as f64;
    let gap = values.iter().enumerate().fold(0.0f64, |gap, (i, v)| {
        gap.max(v - i as f64 / n).max((i + 1) as f64 / n - v)
    });
    gap * n.sqrt()
}

/// Chi-square test on a grid of cells, as a distance in standard deviations.
fn grid<const K: usize>(units: &[[f64; K]]) -> f64 {
    const SIDE: usize = 6;
    let mut counts = vec![0usize; SIDE.pow(K as u32)];
    for unit in units {
        let cell = unit.iter().fold(0, |cell, v| {
            cell * SIDE + ((v * SIDE as f64) as usize).min(SIDE - 1)
        });
        counts[cell] += 1;
    }
    let expected = units.len() as f64 / counts.len() as f64;
    let chi2: f64 = counts
        .iter()
        .map(|&c| (c as f64 - expected).powi(2) / expected)
        .sum();
    let freedom = (counts.len() - 1) as f64;
    (chi2 - freedom) / (2.0 * freedom).sqrt()
}

fn is_uniform<const K: usize>(units: &[[f64; K]]) -> bool {
    (0..K).all(|axis| ks(units.iter().map(|u| u[axis]).collect()) < 1.95) && grid(units) < 4.0
}

fn turn(x: f64, y: f64) -> f64 {
    (y.atan2(x) + PI) / TAU
}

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
fn disk_interior() {
    let points = Disk::new(RADIUS, CENTER_2D).unwrap().sample_interior(N, 1);
    assert!(is_uniform(&disk_units(&points, RADIUS, CENTER_2D)));
}

#[test]
fn disk_surface() {
    let points = Disk::new(RADIUS, CENTER_2D).unwrap().sample_surface(N, 1);
    let units = disk_units(&points, RADIUS, CENTER_2D);
    assert!(units.iter().all(|u| (u[0] - 1.0).abs() < 1e-12));
    assert!(is_uniform(
        &units.iter().map(|u| [u[1]]).collect::<Vec<_>>()
    ));
}

#[test]
fn sphere_interior() {
    let points = Sphere::new(RADIUS, CENTER_3D)
        .unwrap()
        .sample_interior(N, 1);
    assert!(is_uniform(&ball_units(&points, RADIUS, CENTER_3D)));
}

#[test]
fn sphere_surface() {
    let points = Sphere::new(RADIUS, CENTER_3D).unwrap().sample_surface(N, 1);
    let units = ball_units(&points, RADIUS, CENTER_3D);
    assert!(units.iter().all(|u| (u[0] - 1.0).abs() < 1e-12));
    assert!(is_uniform(&without_radius(units)));
}

// The next tests use known wrong formulas. They prove that the checks above
// can fail.

/// Plain evenly spread numbers, to feed the wrong formulas.
fn unit_points() -> Vec<[f64; 3]> {
    let mut state = 1u64;
    let mut next = || {
        // SplitMix64
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) as f64 / u64::MAX as f64
    };
    (0..N).map(|_| [next(), next(), next()]).collect()
}

#[test]
fn checks_accept_good_numbers() {
    assert!(is_uniform(&unit_points()));
}

#[test]
fn checks_reject_disk_with_radius_inside_the_root() {
    let points: Vec<_> = unit_points()
        .iter()
        .map(|[a, b, _]| {
            let r = (RADIUS * a).sqrt();
            [r * (TAU * b).cos(), r * (TAU * b).sin()]
        })
        .collect();
    assert!(!is_uniform(&disk_units(&points, RADIUS, [0.0; 2])));
}

#[test]
fn checks_reject_sphere_with_uniform_polar_angle() {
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

#[test]
fn grid_rejects_linked_axes() {
    // Each axis alone is perfect here. Only the grid sees the problem.
    let units: Vec<_> = unit_points().iter().map(|[a, _, _]| [*a, *a]).collect();
    assert!(!is_uniform(&units));
}
