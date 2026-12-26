use std::f64::consts::{PI, TAU};

use ubiquitous_umbrella::Capsule;

use crate::checks::{interiors, is_uniform, surfaces, turn, unit_points, N};

const RADIUS: f64 = 1.5;
const HEIGHT: f64 = 2.5;
const CENTER: [f64; 3] = [3.0, -7.0, 11.0];

fn capsule() -> Capsule {
    Capsule::new(RADIUS, HEIGHT, CENTER).unwrap()
}

/// (distance to the axis, angle, distance to the lowest point along z)
fn place(p: &[f64; 3]) -> [f64; 3] {
    let [x, y, z] = [0, 1, 2].map(|i| p[i] - CENTER[i]);
    [x.hypot(y), turn(x, y), z + HEIGHT / 2.0 + RADIUS]
}

/// Square of the radius of the slice at a distance from the lowest point.
fn slice(up: f64) -> f64 {
    let from_ball = (RADIUS - up).max(up - RADIUS - HEIGHT).max(0.0);
    RADIUS * RADIUS - from_ball * from_ball
}

/// Volume below a distance from the lowest point, divided by π. The end of a
/// ball cut at height h has a volume of πh²(r - h/3).
fn volume_below(up: f64) -> f64 {
    let cap = |h: f64| h * h * (RADIUS - h / 3.0);
    if up < RADIUS {
        cap(up)
    } else if up < RADIUS + HEIGHT {
        cap(RADIUS) + RADIUS * RADIUS * (up - RADIUS)
    } else {
        let all = 2.0 * cap(RADIUS) + RADIUS * RADIUS * HEIGHT;
        all - cap(HEIGHT + 2.0 * RADIUS - up)
    }
}

/// (volume below this point, area inside this radius in the slice, angle)
fn unit(p: &[f64; 3]) -> [f64; 3] {
    let [r, angle, up] = place(p);
    let total = HEIGHT + 2.0 * RADIUS;
    [
        volume_below(up) / volume_below(total),
        r * r / slice(up),
        angle,
    ]
}

/// (area below this point, angle)
///
/// Archimedes: slices of a ball with the same height have the same area. It
/// is also the area of a slice of the cylinder. So the area grows evenly with
/// the height, from one end of the capsule to the other.
fn unroll(p: &[f64; 3]) -> [f64; 2] {
    let [r, angle, up] = place(p);
    assert!(
        (r * r - slice(up)).abs() < 1e-12,
        "{p:?} is not on the surface"
    );
    [up / (HEIGHT + 2.0 * RADIUS), angle]
}

/// A point of the cylinder part, or of the balls. `level` goes from -1 to 1.
fn point(in_cylinder: bool, r: f64, angle: f64, level: f64) -> [f64; 3] {
    let (ring, z) = if in_cylinder {
        (r, HEIGHT / 2.0 * level)
    } else {
        let end = (HEIGHT / 2.0).copysign(level);
        (r * (1.0 - level * level).sqrt(), end + r * level)
    };
    let (sin, cos) = (TAU * angle).sin_cos();
    [
        CENTER[0] + ring * cos,
        CENTER[1] + ring * sin,
        CENTER[2] + z,
    ]
}

#[test]
fn interior() {
    for points in interiors(&capsule(), N) {
        assert!(is_uniform(&points.iter().map(unit).collect::<Vec<_>>()));
    }
}

#[test]
fn surface() {
    for points in surfaces(&capsule(), N) {
        assert!(is_uniform(&points.iter().map(unroll).collect::<Vec<_>>()));
    }
}

#[test]
fn checks_reject_areas_used_to_share_the_volume() {
    let side = HEIGHT / (HEIGHT + 2.0 * RADIUS);
    let more = unit_points().into_iter().rev();
    let units: Vec<_> = unit_points()
        .iter()
        .zip(more)
        .map(|([part, share, angle], [level, _, _])| {
            let in_cylinder = *part < side;
            let share = if in_cylinder {
                share.sqrt()
            } else {
                share.cbrt()
            };
            unit(&point(
                in_cylinder,
                RADIUS * share,
                *angle,
                2.0 * level - 1.0,
            ))
        })
        .collect();
    assert!(!is_uniform(&units));
}

#[test]
fn checks_reject_uniform_polar_angle_on_the_ends() {
    let side = HEIGHT / (HEIGHT + 2.0 * RADIUS);
    let units: Vec<_> = unit_points()
        .iter()
        .map(|[part, level, angle]| {
            let on_side = *part < side;
            let level = if on_side {
                2.0 * level - 1.0
            } else {
                (PI * level).cos()
            };
            unroll(&point(on_side, RADIUS, *angle, level))
        })
        .collect();
    assert!(!is_uniform(&units));
}
