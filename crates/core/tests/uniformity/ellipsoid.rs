use std::f64::consts::{PI, TAU};

use ubiquitous_umbrella::{Ellipsoid, Shape};

use crate::checks::{interiors, is_uniform, surfaces, turn, unit_points, N};

const RADII: [f64; 3] = [5.0, 0.8, 2.0];
const CENTER: [f64; 3] = [3.0, -7.0, 11.0];

/// Position in the unit ball.
fn shrink(p: &[f64; 3], radii: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| (p[i] - CENTER[i]) / radii[i])
}

/// (volume inside this radius, height, angle)
fn unit(p: &[f64; 3]) -> [f64; 3] {
    let [x, y, z] = shrink(p, RADII);
    let r = (x * x + y * y + z * z).sqrt();
    [r.powi(3), (z / r + 1.0) / 2.0, turn(x, y)]
}

/// The surface, measured with many small flat triangles.
///
/// This uses only the positions of points on the surface. It does not use
/// the area factor of the sampler, so it cannot repeat an error in it.
struct Map {
    radii: [f64; 3],
    /// Area from the top to the start of each strip.
    strips: Vec<f64>,
    /// For each strip, area from the first angle to the start of each cell.
    cells: Vec<Vec<f64>>,
}

impl Map {
    const SIDE: usize = 400;

    fn new(radii: [f64; 3]) -> Self {
        let side = Self::SIDE as f64;
        let corner = |i: usize, j: usize| {
            let (sin, cos) = (PI * i as f64 / side).sin_cos();
            let (sin_turn, cos_turn) = (TAU * j as f64 / side - PI).sin_cos();
            let [a, b, c] = radii;
            [a * sin * cos_turn, b * sin * sin_turn, c * cos]
        };
        let cells: Vec<_> = (0..Self::SIDE)
            .map(|i| {
                running_sum((0..Self::SIDE).map(|j| {
                    let [p, q] = [corner(i, j), corner(i + 1, j + 1)];
                    area([p, corner(i, j + 1), q]) + area([p, corner(i + 1, j), q])
                }))
            })
            .collect();
        let strips = running_sum(cells.iter().map(|cells| cells[Self::SIDE]));
        Self {
            radii,
            strips,
            cells,
        }
    }

    /// (area above this point, area of its strip before this point)
    fn unroll(&self, p: &[f64; 3]) -> [f64; 2] {
        let [x, y, z] = shrink(p, self.radii);
        assert!(
            (x * x + y * y + z * z - 1.0).abs() < 1e-9,
            "{p:?} is not on the surface"
        );
        let polar = z.clamp(-1.0, 1.0).acos() / PI;
        let strip = ((polar * Self::SIDE as f64) as usize).min(Self::SIDE - 1);
        [
            share(&self.strips, polar),
            share(&self.cells[strip], turn(x, y)),
        ]
    }
}

fn area([a, b, c]: [[f64; 3]; 3]) -> f64 {
    let [u, v] = [b, c].map(|p| [0, 1, 2].map(|i| p[i] - a[i]));
    let cross = [0, 1, 2].map(|i| {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        u[j] * v[k] - u[k] * v[j]
    });
    cross.iter().map(|v| v * v).sum::<f64>().sqrt() / 2.0
}

/// Starts with 0 and ends with the total.
fn running_sum(values: impl Iterator<Item = f64>) -> Vec<f64> {
    let mut total = 0.0;
    let mut sums = vec![0.0];
    sums.extend(values.map(|v| {
        total += v;
        total
    }));
    sums
}

/// Share of the total at a position from 0 to 1.
fn share(sums: &[f64], position: f64) -> f64 {
    let last = sums.len() - 1;
    let place = position * last as f64;
    let i = (place as usize).min(last - 1);
    (sums[i] + (place - i as f64) * (sums[i + 1] - sums[i])) / sums[last]
}

fn surface_is_uniform(radii: [f64; 3]) -> bool {
    let map = Map::new(radii);
    surfaces(&Ellipsoid::new(radii, CENTER).unwrap(), N)
        .iter()
        .all(|points| is_uniform(&points.iter().map(|p| map.unroll(p)).collect::<Vec<_>>()))
}

#[test]
fn interior() {
    for points in interiors(&Ellipsoid::new(RADII, CENTER).unwrap(), N) {
        assert!(is_uniform(&points.iter().map(unit).collect::<Vec<_>>()));
    }
}

#[test]
fn surface() {
    assert!(surface_is_uniform(RADII));
}

#[test]
fn surface_of_a_flat_one() {
    assert!(surface_is_uniform([3.0, 2.0, 0.02]));
}

#[test]
fn surface_of_a_long_one() {
    assert!(surface_is_uniform([0.05, 0.03, 4.0]));
}

#[test]
fn surface_of_an_almost_round_one() {
    assert!(surface_is_uniform([1.0, 1.02, 0.97]));
}

/// Many more points, to see a much smaller error. The map is not exact
/// enough for this, but the number of points above a height is known for a
/// surface that is round around z.
#[test]
fn surface_is_uniform_with_many_points() {
    let (wide, high) = (2.0, 1.0);
    let ellipsoid = Ellipsoid::new([wide, wide, high], [0.0; 3]).unwrap();
    // Area from the middle to the height z, from the known integral.
    let k = (wide * wide - high * high) / high.powi(4);
    let area = |z: f64| {
        let s = (1.0 + k * z * z).sqrt();
        z * s + (k.sqrt() * z).asinh() / k.sqrt()
    };
    let largest_gap = |points: Vec<[f64; 3]>| {
        let n = points.len() as f64;
        let mut heights: Vec<_> = points
            .iter()
            .map(|p| area(p[2]) / area(high) / 2.0 + 0.5)
            .collect();
        heights.sort_by(f64::total_cmp);
        heights.iter().enumerate().fold(0.0f64, |gap, (i, v)| {
            gap.max((v - (i as f64 + 0.5) / n).abs())
        })
    };
    let n = 20_000_000;
    let gap = largest_gap(ellipsoid.sample_surface(n, 3));
    assert!(gap * (n as f64).sqrt() < 1.95, "{gap}");
    // Even points have one height in each of the n equal parts.
    let n = 1 << 20;
    let gap = largest_gap(ellipsoid.sample_surface_even(n, 3));
    assert!(gap < 0.51 / n as f64, "{gap}");
}

/// The known area of a sphere and of a very flat ellipsoid.
#[test]
fn map_measures_the_right_area() {
    let area = |radii| Map::new(radii).strips[Map::SIDE];
    assert!((area([2.0; 3]) / (16.0 * PI) - 1.0).abs() < 1e-4);
    assert!((area([3.0, 2.0, 1e-6]) / (12.0 * PI) - 1.0).abs() < 1e-4);
}

#[test]
fn checks_reject_a_stretched_uniform_sphere() {
    let map = Map::new(RADII);
    let units: Vec<_> = unit_points()
        .iter()
        .map(|[height, angle, _]| {
            let z = 2.0 * height - 1.0;
            let ring = (1.0 - z * z).sqrt();
            let (sin, cos) = (TAU * angle).sin_cos();
            let sphere = [ring * cos, ring * sin, z];
            map.unroll(&[0, 1, 2].map(|i| CENTER[i] + RADII[i] * sphere[i]))
        })
        .collect();
    assert!(!is_uniform(&units));
}
