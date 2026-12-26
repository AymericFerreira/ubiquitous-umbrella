use ubiquitous_umbrella::Cuboid;

use crate::checks::{interiors, is_uniform, surfaces, unit_points, N};

pub const SIZE: [f64; 3] = [5.0, 0.8, 2.0];
pub const CENTER: [f64; 3] = [3.0, -7.0, 11.0];

fn cuboid() -> Cuboid {
    Cuboid::new(SIZE, CENTER).unwrap()
}

/// Position in the unit cube.
pub fn unit(p: &[f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| (p[i] - CENTER[i]) / SIZE[i] + 0.5)
}

/// Puts the 6 faces side by side in the unit square. Each face is as wide as
/// its share of the surface.
pub fn unroll(p: &[f64; 3]) -> [f64; 2] {
    let u = unit(p);
    let mut before = 0.0;
    let mut place = None;
    for axis in 0..3 {
        let (i, j) = ((axis + 1) % 3, (axis + 2) % 3);
        let area = SIZE[i] * SIZE[j];
        for side in [0.0, 1.0] {
            if (u[axis] - side).abs() < 1e-12 {
                place = Some((before + area * u[i], u[j]));
            }
            before += area;
        }
    }
    let (along, across) = place.expect("the point is on a face");
    [along / before, across]
}

#[test]
fn interior() {
    for points in interiors(&cuboid(), N) {
        assert!(is_uniform(&points.iter().map(unit).collect::<Vec<_>>()));
    }
}

#[test]
fn surface() {
    for points in surfaces(&cuboid(), N) {
        assert!(is_uniform(&points.iter().map(unroll).collect::<Vec<_>>()));
    }
}

#[test]
fn checks_reject_same_number_of_points_on_each_face() {
    let units: Vec<_> = unit_points()
        .iter()
        .map(|[face, a, b]| {
            let face = (face * 6.0).min(5.0) as usize;
            let mut unit = [*a, *b, *a];
            unit[(face / 2 + 1) % 3] = *a;
            unit[(face / 2 + 2) % 3] = *b;
            unit[face / 2] = (face % 2) as f64;
            unroll(&[0, 1, 2].map(|i| CENTER[i] + SIZE[i] * (unit[i] - 0.5)))
        })
        .collect();
    assert!(!is_uniform(&units));
}
