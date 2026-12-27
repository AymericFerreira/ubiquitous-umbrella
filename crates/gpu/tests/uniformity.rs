//! Checks the law of the GPU points alone, without the CPU points. This is for
//! the two shapes where a rounded number can change a choice.

use std::f64::consts::{PI, TAU};

use ubiquitous_umbrella::{Ellipsoid, Torus};
use ubiquitous_umbrella_gpu::{Error, Gpu, GpuShape};

const N: usize = 5_000_000;

fn gpu() -> Option<Gpu> {
    match Gpu::new() {
        Ok(gpu) => Some(gpu),
        Err(Error::NoGpu(why)) if std::env::var_os("UMBRELLA_REQUIRE_GPU").is_none() => {
            println!("SKIPPED, no GPU: {why}");
            None
        }
        Err(e) => panic!("{e}"),
    }
}

fn sample(shape: &impl GpuShape<3>, surface: bool) -> Option<Vec<[f64; 3]>> {
    let gpu = gpu()?;
    let points = if surface {
        gpu.sample_surface(shape, N, 11).unwrap()
    } else {
        gpu.sample_interior(shape, N, 11).unwrap()
    };
    let points = gpu.read(&points).unwrap();
    Some(points.iter().map(|p| p.map(f64::from)).collect())
}

/// Chi-square test on a grid of cells, as a distance in standard deviations.
/// The numbers must fill the unit cube evenly.
fn grid<const K: usize>(units: impl Iterator<Item = [f64; K]>) -> f64 {
    const SIDE: usize = 24;
    let mut counts = vec![0u64; SIDE.pow(K as u32)];
    for unit in units {
        let cell = unit.iter().fold(0, |cell, v| {
            cell * SIDE + ((v * SIDE as f64) as usize).min(SIDE - 1)
        });
        counts[cell] += 1;
    }
    let total: u64 = counts.iter().sum();
    let expected = total as f64 / counts.len() as f64;
    let square = |c: &u64| (*c as f64 - expected).powi(2) / expected;
    let freedom = (counts.len() - 1) as f64;
    (counts.iter().map(square).sum::<f64>() - freedom) / (2.0 * freedom).sqrt()
}

/// (share of the tube before this tube angle, angle around the ring, volume
/// inside this tube radius)
fn torus_unit([x, y, z]: [f64; 3], major: f64, minor: f64) -> [f64; 3] {
    let out = x.hypot(y) - major;
    let (r, tube) = (out.hypot(z), z.atan2(out));
    // The length around the ring is in proportion to major + r cos(tube).
    let before = tube + r / major * tube.sin();
    [
        (before + PI) / TAU,
        (y.atan2(x) + PI) / TAU,
        (r / minor).powi(2),
    ]
}

#[test]
fn torus() {
    for (major, minor) in [(1.5, 1.0), (1.0, 1.0)] {
        let shape = Torus::new(major, minor, [0.0; 3]).unwrap();
        let Some(inside) = sample(&shape, false) else {
            return;
        };
        let score = grid(inside.iter().map(|p| torus_unit(*p, major, minor)));
        println!("torus {major} {minor}, interior: {score:.2}");
        assert!(score.abs() < 4.0);
        let on_surface = sample(&shape, true).unwrap();
        let units = on_surface.iter().map(|p| torus_unit(*p, major, minor));
        let score = grid(units.map(|[tube, ring, _]| [tube, ring]));
        println!("torus {major} {minor}, surface: {score:.2}");
        assert!(score.abs() < 4.0);
    }
}

/// The largest error of some means over the surface, in standard deviations.
///
/// Let n be the direction that points out of the surface. The theorem of Gauss
/// gives the mean of n · F over the surface from the mean of the divergence of
/// F over the volume. So these must have a mean of 0 on an even surface:
/// - n_x x - n_y y, and the same for the other pairs of axes,
/// - n_x x (x² - 3a²/5) and the same for y and z,
/// - n_x x y² - n_y y b²/5, and the same for the other pairs.
///
/// No area and no area factor is needed.
fn gauss(points: &[[f64; 3]], radii: [f64; 3]) -> f64 {
    let mut sums = [[0.0f64; 2]; 9];
    for p in points {
        let q = [0, 1, 2].map(|i| p[i] / (radii[i] * radii[i]));
        let length = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt();
        let flow = [0, 1, 2].map(|i| p[i] * q[i] / length);
        for i in 0..3 {
            let j = (i + 1) % 3;
            let (a, b) = (radii[i] * radii[i], radii[j] * radii[j]);
            let values = [
                flow[i] - flow[j],
                flow[i] * (p[i] * p[i] / a - 0.6),
                flow[i] * p[j] * p[j] / b - flow[j] * 0.2,
            ];
            for (k, value) in values.into_iter().enumerate() {
                sums[3 * i + k][0] += value;
                sums[3 * i + k][1] += value * value;
            }
        }
    }
    sums.iter().fold(0.0, |worst, [sum, squares]| {
        worst.max(sum.abs() / squares.sqrt())
    })
}

#[test]
fn ellipsoid() {
    for radii in [[4.0, 2.0, 1.0], [0.5, 0.4, 3.0], [3.0, 2.0, 0.1]] {
        let shape = Ellipsoid::new(radii, [0.0; 3]).unwrap();
        let Some(on_surface) = sample(&shape, true) else {
            return;
        };
        let score = gauss(&on_surface, radii);
        println!("ellipsoid {radii:?}, surface: {score:.2}");
        assert!(score < 4.5);
        // The three axes cut the surface in 8 equal parts.
        let units = on_surface
            .iter()
            .map(|p| p.map(|v| if v < 0.0 { 0.0 } else { 0.5 }));
        let parts = units.fold([0u32; 8], |mut parts, [x, y, z]| {
            parts[(8.0 * x + 4.0 * y + 2.0 * z) as usize] += 1;
            parts
        });
        let expected = N as f64 / 8.0;
        let worst = parts.iter().map(|c| (f64::from(*c) - expected).abs());
        assert!(
            worst.fold(0.0, f64::max) < 4.5 * expected.sqrt(),
            "{parts:?}"
        );

        let inside = sample(&shape, false).unwrap();
        let score = grid(inside.iter().map(|p| {
            let [x, y, z] = [0, 1, 2].map(|i| p[i] / radii[i]);
            let r = (x * x + y * y + z * z).sqrt();
            [r.powi(3), (z / r + 1.0) / 2.0, (y.atan2(x) + PI) / TAU]
        }));
        println!("ellipsoid {radii:?}, interior: {score:.2}");
        assert!(score.abs() < 4.0);
    }
}

/// A stretched even sphere is wrong, and the check must see it, also when the
/// ellipsoid is almost round.
#[test]
fn gauss_rejects_a_stretched_sphere() {
    let sphere = Ellipsoid::new([1.0; 3], [0.0; 3]).unwrap();
    let Some(points) = sample(&sphere, true) else {
        return;
    };
    assert!(gauss(&points, [1.0; 3]) < 4.5);
    for radii in [[4.0, 2.0, 1.0], [1.0, 1.0, 1.02]] {
        let stretched: Vec<_> = points
            .iter()
            .map(|p| [0, 1, 2].map(|i| p[i] * radii[i]))
            .collect();
        let score = gauss(&stretched, radii);
        println!("stretched sphere {radii:?}: {score:.0}");
        assert!(score > 10.0);
    }
}
