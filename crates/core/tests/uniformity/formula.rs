//! The shares of the area and of the volume are worked out by hand here, or
//! they come from the shapes that have their own direct method.

use std::f64::consts::PI;

use ubiquitous_umbrella::{Ellipsoid, Formula, Shape, Torus};

use crate::checks::{is_uniform, turn, N};

fn solid(text: &str) -> Formula<3> {
    Formula::new(text, [-2.0; 3], [2.0; 3]).unwrap()
}

fn flat(text: &str) -> Formula<2> {
    Formula::new(text, [-2.0; 2], [2.0; 2]).unwrap()
}

fn check<const D: usize, const K: usize, const L: usize>(
    shape: &Formula<D>,
    interior: impl Fn(&[f64; D]) -> [f64; K],
    surface: impl Fn(&[f64; D]) -> [f64; L],
) {
    let units: Vec<_> = shape.sample_interior(N, 1).iter().map(interior).collect();
    assert!(is_uniform(&units), "{shape:?}: interior");
    let units: Vec<_> = shape.sample_surface(N, 1).iter().map(surface).collect();
    assert!(is_uniform(&units), "{shape:?}: surface");
}

/// Compares two sets of points with a chi-square test on a grid of cells.
fn are_alike(a: &[[f64; 3]], b: &[[f64; 3]]) -> bool {
    const SIDE: usize = 10;
    let all = || a.iter().chain(b);
    let low = [0, 1, 2].map(|i| all().fold(f64::INFINITY, |low, p| low.min(p[i])));
    let high = [0, 1, 2].map(|i| all().fold(f64::NEG_INFINITY, |high, p| high.max(p[i])));
    let count = |points: &[[f64; 3]]| {
        let mut counts = vec![0.0; SIDE * SIDE * SIDE];
        for p in points {
            let cell = (0..3).fold(0, |cell, i| {
                let place = (p[i] - low[i]) / (high[i] - low[i]) * SIDE as f64;
                cell * SIDE + (place as usize).min(SIDE - 1)
            });
            counts[cell] += 1.0;
        }
        counts
    };
    // Both sets have the same number of points.
    let cells: Vec<(f64, f64)> = count(a)
        .into_iter()
        .zip(count(b))
        .filter(|(p, q)| p + q >= 20.0)
        .collect();
    let chi2: f64 = cells.iter().map(|(p, q)| (p - q).powi(2) / (p + q)).sum();
    let freedom = cells.len() as f64;
    (chi2 - freedom) / (2.0 * freedom).sqrt() < 4.0
}

/// (volume inside this radius, height, angle)
fn ball([x, y, z]: &[f64; 3]) -> [f64; 3] {
    let r = (x * x + y * y + z * z).sqrt();
    [r.powi(3), (z / r + 1.0) / 2.0, turn(*x, *y)]
}

#[test]
fn sphere() {
    let on_sphere = |p: &[f64; 3]| {
        let [volume, height, angle] = ball(p);
        assert!((volume - 1.0).abs() < 1e-13);
        [height, angle]
    };
    check(&solid("x^2 + y^2 + z^2 - 1"), ball, on_sphere);
    // The same shape with a slope that is not smooth in the center.
    check(&solid("sqrt(x^2 + y^2 + z^2) - 1"), ball, on_sphere);
}

#[test]
fn ellipsoid() {
    let text = "((x-3)/5)^2 + ((y+7)/0.8)^2 + ((z-11)/2)^2 - 1";
    let formula = Formula::new(text, [-3.0, -8.0, 8.5], [8.5, -6.0, 13.5]).unwrap();
    let same = Ellipsoid::new([5.0, 0.8, 2.0], [3.0, -7.0, 11.0]).unwrap();
    assert!(are_alike(
        &formula.sample_interior(N, 1),
        &same.sample_interior(N, 2)
    ));
    let surface = formula.sample_surface(N, 1);
    assert!(are_alike(&surface, &same.sample_surface(N, 2)));
    // The test can fail: points of the sphere, stretched like this ellipsoid.
    let stretched: Vec<_> = solid("x^2 + y^2 + z^2 - 1")
        .sample_surface(N, 1)
        .iter()
        .map(|[x, y, z]| [5.0 * x + 3.0, 0.8 * y - 7.0, 2.0 * z + 11.0])
        .collect();
    assert!(!are_alike(&stretched, &surface));
}

#[test]
fn torus() {
    let text = "(sqrt((x-3)^2 + (y+7)^2) - 2.5)^2 + (z-11)^2 - 1.5^2";
    let formula = Formula::new(text, [-1.5, -11.5, 9.0], [7.5, -2.5, 13.0]).unwrap();
    let same = Torus::new(2.5, 1.5, [3.0, -7.0, 11.0]).unwrap();
    assert!(are_alike(
        &formula.sample_interior(N, 1),
        &same.sample_interior(N, 2)
    ));
    assert!(are_alike(
        &formula.sample_surface(N, 1),
        &same.sample_surface(N, 2)
    ));
}

/// A cone from its base at z = 0 to its tip at z = 1.
#[test]
fn cone_with_its_tip() {
    let cone = solid("max(sqrt(x^2 + y^2) + z - 1, -z)");
    let interior = |[x, y, z]: &[f64; 3]| {
        let slice = 1.0 - z;
        [slice.powi(3), (x.hypot(*y) / slice).powi(2), turn(*x, *y)]
    };
    // The base has an area of pi, and the side has pi times the root of 2.
    let side = 2f64.sqrt();
    let surface = |[x, y, z]: &[f64; 3]| {
        let r = x.hypot(*y);
        let area = if z.abs() < 1e-12 {
            r * r
        } else {
            assert!((r + z - 1.0).abs() < 1e-12);
            1.0 + side * (1.0 - r * r)
        };
        [area / (1.0 + side), turn(*x, *y)]
    };
    check(&cone, interior, surface);
}

/// Puts the 6 faces of the cube from -1 to 1 one after the other.
fn face_of_cube(p: &[f64; 3]) -> [f64; 2] {
    let axis = (0..3).find(|i| p[*i].abs() == 1.0).unwrap();
    let face = 2 * axis + usize::from(p[axis] > 0.0);
    let [u, v] = [(axis + 1) % 3, (axis + 2) % 3].map(|i| (p[i] + 1.0) / 2.0);
    [(face as f64 + u) / 6.0, v]
}

#[test]
fn cube_from_a_maximum() {
    let text = "max(abs(x), abs(y), abs(z)) - 1";
    let interior = |p: &[f64; 3]| p.map(|v| (v + 1.0) / 2.0);
    check(&solid(text), interior, face_of_cube);
    // The surface is exactly on the sides of the box, or it is the box.
    for text in [text, "max(abs(x), abs(y)) - 1", "-1"] {
        let formula = Formula::new(text, [-1.0; 3], [1.0; 3]).unwrap();
        check(&formula, interior, face_of_cube);
    }
}

/// On a sphere, the area between two heights depends only on their distance.
/// So here the area is even along x, from -1.5 to 1.5.
#[test]
fn two_spheres_from_a_minimum() {
    let shape = solid("min((x-0.5)^2 + y^2 + z^2, (x+0.5)^2 + y^2 + z^2) - 1");
    let interior = |[x, y, z]: &[f64; 3]| {
        let along = x.abs();
        let slice = 1.0 - (along - 0.5).powi(2);
        // The volume from the middle to this slice, divided by pi.
        let volume = along - ((along - 0.5).powi(3) + 0.125) / 3.0;
        [
            (volume / 1.125).copysign(*x) / 2.0 + 0.5,
            (y * y + z * z) / slice,
            turn(*y, *z),
        ]
    };
    let surface = |[x, y, z]: &[f64; 3]| [(x + 1.5) / 3.0, turn(*y, *z)];
    check(&shape, interior, surface);
}

/// The box cuts a cylinder. Its two ends are then a part of the surface.
#[test]
fn a_shape_that_is_cut_by_the_box() {
    let shape = Formula::new("x^2 + y^2 - 1", [-2.0, -2.0, -1.0], [2.0, 2.0, 2.0]).unwrap();
    let interior = |[x, y, z]: &[f64; 3]| [x * x + y * y, turn(*x, *y), (z + 1.0) / 3.0];
    // The side has an area of 6 pi, and each end has pi.
    let surface = |[x, y, z]: &[f64; 3]| {
        let square = x * x + y * y;
        let area = if *z == -1.0 {
            square
        } else if *z == 2.0 {
            1.0 + square
        } else {
            assert!((square - 1.0).abs() < 1e-13);
            2.0 + 6.0 * (z + 1.0) / 3.0
        };
        [area / 8.0, turn(*x, *y)]
    };
    check(&shape, interior, surface);
}

#[test]
fn circle() {
    let disk = |[x, y]: &[f64; 2]| [x * x + y * y, turn(*x, *y)];
    check(&flat("x^2 + y^2 - 1"), disk, |[x, y]| [turn(*x, *y)]);
    check(&flat("-1/(x^2 + y^2) + 1"), disk, |[x, y]| [turn(*x, *y)]);
}

/// The triangle with the corners (0, 0), (1, 0) and (0, 1).
#[test]
fn flat_shape_with_corners() {
    let interior = |[x, y]: &[f64; 2]| [(x + y).powi(2), y / (x + y)];
    let outline = |[x, y]: &[f64; 2]| {
        let long = 2f64.sqrt();
        let along = if y.abs() < 1e-14 {
            *x
        } else if x.abs() < 1e-14 {
            1.0 + y
        } else {
            assert!((x + y - 1.0).abs() < 1e-14);
            2.0 + long * y
        };
        [along / (2.0 + long)]
    };
    check(&flat("max(x + y - 1, -x, -y)"), interior, outline);
}

/// Three quarters of a disk, with an inward corner in the center.
#[test]
fn flat_shape_with_an_inward_corner() {
    let shape = flat("max(x^2 + y^2 - 1, min(x, y))");
    // The angle goes from 0 at the side along y to 1 at the side along x.
    let part = |x: f64, y: f64| (y.atan2(x) - PI / 2.0).rem_euclid(2.0 * PI) / (1.5 * PI);
    let interior = |[x, y]: &[f64; 2]| [x * x + y * y, part(*x, *y)];
    let arc = 1.5 * PI;
    let surface = |[x, y]: &[f64; 2]| {
        let along = if x.abs() < 1e-14 {
            *y
        } else if y.abs() < 1e-14 {
            1.0 + x
        } else {
            2.0 + arc * part(*x, *y)
        };
        [along / (2.0 + arc)]
    };
    check(&shape, interior, surface);
}
