//! The basic surfaces of a CAD file, each with two coordinates.

use std::f64::consts::TAU;

use super::poly::{sign_changes, Roots};
use crate::{
    flat::{cross, dot, minus},
    math::{length, sin_cos_turn},
    region::unit,
};

type Point = [f64; 3];

/// A place, with three directions at right angles.
#[derive(Clone, Copy, Debug)]
pub(super) struct Frame {
    pub origin: Point,
    axes: [Point; 3],
}

impl Frame {
    /// Creates a frame from its z axis and a direction for its x axis. The
    /// second one can be a little off a right angle, as in the STEP standard.
    pub fn new(origin: Point, z: Point, x: Point) -> Option<Self> {
        if length(z) == 0.0 {
            return None;
        }
        let z = unit(z);
        let along = dot(x, z);
        let x = [0, 1, 2].map(|i| x[i] - along * z[i]);
        if length(x) < 1e-12 {
            return None;
        }
        let x = unit(x);
        let y = cross(z, x);
        Some(Self {
            origin,
            axes: [x, y, z],
        })
    }

    pub fn to_local(self, p: Point) -> Point {
        self.turn_to_local(minus(p, self.origin))
    }

    pub fn turn_to_local(&self, v: Point) -> Point {
        self.axes.map(|axis| dot(axis, v))
    }

    pub fn to_global(self, p: Point) -> Point {
        let v = self.turn_to_global(p);
        [0, 1, 2].map(|i| self.origin[i] + v[i])
    }

    pub fn turn_to_global(&self, v: Point) -> Point {
        let [x, y, z] = self.axes;
        [0, 1, 2].map(|i| v[0] * x[i] + v[1] * y[i] + v[2] * z[i])
    }

    /// For each axis of the space, how long a unit step at a right angle to the
    /// z axis can be along it.
    pub fn across(&self) -> Point {
        self.axes[2].map(|v| ((1.0 - v) * (1.0 + v)).max(0.0).sqrt())
    }

    /// Moves this frame from the inside of `outer` to the outside.
    pub fn placed_in(&self, outer: &Frame) -> Self {
        Self {
            origin: outer.to_global(self.origin),
            axes: self.axes.map(|axis| outer.turn_to_global(axis)),
        }
    }

    /// Tells if two frames are the same, except for rounding.
    pub fn is_like(&self, other: &Self) -> bool {
        let size = 1.0 + length(self.origin);
        length(minus(self.origin, other.origin)) < 1e-9 * size
            && (0..3).all(|i| length(minus(self.axes[i], other.axes[i])) < 1e-9)
    }

    /// The frame that undoes this one.
    pub fn inverse(&self) -> Self {
        let [x, y, z] = self.axes;
        Self {
            origin: self.turn_to_local(self.origin).map(|v| -v),
            axes: [0, 1, 2].map(|i| [x[i], y[i], z[i]]),
        }
    }
}

/// Returns the part of a full turn, from 0 (included) to 1 (excluded), of a
/// direction in the plane.
pub(super) fn turn_of(x: f64, y: f64) -> f64 {
    let size = x.abs() + y.abs();
    if size == 0.0 {
        return 0.0;
    }
    // Go around a square instead of a circle. This is at most 5 degrees off.
    let share = y / size;
    let guess = if x < 0.0 {
        2.0 - share
    } else if y < 0.0 {
        4.0 + share
    } else {
        share
    };
    let mut turn = guess / 4.0;
    // Each round takes what is left as a small angle. The error e becomes
    // about e^3 / 3.
    for _ in 0..3 {
        let (sin, cos) = sin_cos_turn(turn.clamp(0.0, 1.0));
        turn += (y * cos - x * sin) / (x * cos + y * sin) / TAU;
    }
    if turn < 0.0 {
        turn += 1.0;
    }
    if turn >= 1.0 {
        turn - 1.0
    } else {
        turn
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Kind {
    Plane,
    Cylinder {
        radius: f64,
    },
    /// The radius grows along the axis: it is `radius` at the origin.
    Cone {
        radius: f64,
        sin: f64,
        cos: f64,
    },
    Sphere {
        radius: f64,
    },
    Torus {
        major: f64,
        minor: f64,
    },
}

/// A surface with two coordinates `s` and `t`.
///
/// | | s | t |
/// | --- | --- | --- |
/// | plane | x | y |
/// | cylinder, cone, sphere | turn around the axis | height |
/// | torus | turn around the axis | turn around the tube |
///
/// Seen from the side of the normal, `t` is on the left of `s`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Surface {
    pub frame: Frame,
    pub kind: Kind,
}

impl Surface {
    /// Tells if `s` is a turn, so 0 and 1 are the same place.
    pub fn s_turns(&self) -> bool {
        !matches!(self.kind, Kind::Plane)
    }

    pub fn t_turns(&self) -> bool {
        matches!(self.kind, Kind::Torus { .. })
    }

    /// The radius around the axis at a height of a cone.
    fn cone_radius(radius: f64, sin: f64, cos: f64, height: f64) -> f64 {
        radius + height * (sin / cos)
    }

    /// Returns the point of two coordinates, in the frame.
    pub fn at(&self, [s, t]: [f64; 2]) -> Point {
        let (ring, up) = match self.kind {
            Kind::Plane => return [s, t, 0.0],
            Kind::Cylinder { radius } => (radius, t),
            Kind::Cone { radius, sin, cos } => (Self::cone_radius(radius, sin, cos, t), t),
            Kind::Sphere { radius } => (((radius - t) * (radius + t)).max(0.0).sqrt(), t),
            Kind::Torus { major, minor } => {
                let (sin, cos) = sin_cos_turn(t);
                (major + minor * cos, minor * sin)
            }
        };
        let (sin, cos) = sin_cos_turn(s);
        [ring * cos, ring * sin, up]
    }

    /// Returns the coordinates of the place on the surface that is close to a
    /// point in the frame.
    pub fn coordinates(&self, [x, y, z]: Point) -> [f64; 2] {
        let t = match self.kind {
            Kind::Plane => return [x, y],
            Kind::Cylinder { .. } => z,
            // Straight to the cone, and not along its radius.
            Kind::Cone { radius, sin, cos } => {
                let out = length([x, y]) - radius;
                (z * cos + out * sin) * cos
            }
            Kind::Sphere { radius } => {
                let size = length([x, y, z]);
                if size == 0.0 {
                    0.0
                } else {
                    z / size * radius
                }
            }
            Kind::Torus { major, .. } => turn_of(length([x, y]) - major, z),
        };
        [turn_of(x, y), t]
    }

    /// The area for one unit of `s` and one unit of `t`.
    pub fn density(&self, t: f64) -> f64 {
        match self.kind {
            Kind::Plane => 1.0,
            Kind::Cylinder { radius } | Kind::Sphere { radius } => TAU * radius,
            Kind::Cone { radius, sin, cos } => {
                TAU * Self::cone_radius(radius, sin, cos, t).max(0.0) / cos
            }
            Kind::Torus { major, minor } => {
                let (_, cos) = sin_cos_turn(t);
                TAU * TAU * minor * (major + minor * cos)
            }
        }
    }

    /// The largest density between two values of `t`.
    pub fn largest_density(&self, [low, high]: [f64; 2]) -> f64 {
        // The outer side of a torus is at 0 and at 1, so the density is never
        // above both ends.
        self.density(low).max(self.density(high))
    }

    /// How far a patch can go out of the box around its four corners.
    pub fn bulge(&self, [s, t]: [[f64; 2]; 2]) -> f64 {
        let round = |radius: f64, [from, to]: [f64; 2]| {
            let angle = TAU * (to - from);
            // An arc goes away from its chord by r (1 - cos(angle / 2)).
            radius * (angle * angle / 8.0).min(2.0)
        };
        match self.kind {
            Kind::Plane => 0.0,
            Kind::Cylinder { radius } => round(radius, s),
            Kind::Cone { radius, sin, cos } => {
                let [a, b] = t.map(|t| Self::cone_radius(radius, sin, cos, t).max(0.0));
                round(a.max(b), s)
            }
            Kind::Sphere { radius } => {
                // Along a meridian, the angle comes from the two heights.
                let ring = |t: f64| ((radius - t) * (radius + t)).max(0.0).sqrt();
                let chord = length([ring(t[1]) - ring(t[0]), t[1] - t[0]]) / radius;
                // An arc is at most pi / 2 times its chord.
                let angle = 1.571 * chord;
                round(radius, s) + radius * (angle * angle / 8.0)
            }
            Kind::Torus { major, minor } => round(major + minor, s) + round(minor, t),
        }
    }

    /// The unit normal at a point, in the frame. It points away from the axis,
    /// from the center or from the middle of the tube. For a plane it is the z
    /// axis.
    pub fn normal(&self, [x, y, z]: Point) -> Point {
        match self.kind {
            Kind::Plane => [0.0, 0.0, 1.0],
            Kind::Cylinder { .. } => unit([x, y, 0.0]),
            Kind::Cone { sin, cos, .. } => {
                let [x, y] = unit([x, y]);
                [x * cos, y * cos, -sin]
            }
            Kind::Sphere { .. } => unit([x, y, z]),
            Kind::Torus { major, .. } => {
                let ring = length([x, y]);
                let [cos, sin] = unit([x, y]);
                let [out, up] = unit([ring - major, z]);
                [out * cos, out * sin, up]
            }
        }
    }

    /// No point of the surface is closer than this.
    pub fn distance(&self, p: Point) -> f64 {
        let [x, y, z] = self.frame.to_local(p);
        match self.kind {
            Kind::Plane => z.abs(),
            Kind::Cylinder { radius } => (length([x, y]) - radius).abs(),
            Kind::Cone { radius, sin, cos } => ((length([x, y]) - radius) * cos - z * sin).abs(),
            Kind::Sphere { radius } => (length([x, y, z]) - radius).abs(),
            Kind::Torus { major, minor } => (length([length([x, y]) - major, z]) - minor).abs(),
        }
    }

    /// Returns how far to go from `p` along the unit vector `d` to cross the
    /// surface, between two distances. Both `p` and `d` are in the frame.
    pub fn crossings(&self, p: Point, d: Point, [low, high]: [f64; 2]) -> Roots {
        // Start at the place closest to the origin. Then the numbers are
        // smaller, and there is less rounding.
        let start = -dot(p, d);
        let q = [0, 1, 2].map(|i| p[i] + start * d[i]);
        let mut found = Roots::default();
        let mut keep = |k: f64| {
            let k = k + start;
            if low < k && k < high {
                found.push(k);
            }
        };
        match self.kind {
            Kind::Plane => {
                if d[2] != 0.0 {
                    keep(-q[2] / d[2]);
                }
            }
            Kind::Cylinder { radius } => {
                let a = d[0] * d[0] + d[1] * d[1];
                let b = q[0] * d[0] + q[1] * d[1];
                let c = q[0] * q[0] + q[1] * q[1] - radius * radius;
                quadratic(a, b, c).into_iter().flatten().for_each(keep);
            }
            Kind::Cone { radius, sin, cos } => {
                let slope = sin / cos;
                let (ring, grow) = (radius + q[2] * slope, d[2] * slope);
                let a = d[0] * d[0] + d[1] * d[1] - grow * grow;
                let b = q[0] * d[0] + q[1] * d[1] - ring * grow;
                let c = q[0] * q[0] + q[1] * q[1] - ring * ring;
                // The equation also has a second cone, on the other side of
                // the tip.
                let is_real = |k: &f64| ring + k * grow >= 0.0;
                let both = quadratic(a, b, c).into_iter().flatten();
                both.filter(is_real).for_each(keep);
            }
            Kind::Sphere { radius } => {
                let c = dot(q, q) - radius * radius;
                quadratic(1.0, dot(q, d), c)
                    .into_iter()
                    .flatten()
                    .for_each(keep);
            }
            Kind::Torus { major, minor } => {
                // (|x|² + R² - r²)² = 4 R² (x² + y²), with a size of about 1.
                let size = major + minor;
                let q = q.map(|v| v / size);
                let (big, small) = (major / size, minor / size);
                let reach = 1.0 - dot(q, q);
                if reach > 0.0 {
                    let reach = reach.sqrt() * (1.0 + 1e-9);
                    let e = dot(q, q) + (big - small) * (big + small);
                    let qd = 2.0 * dot(q, d);
                    let four = 4.0 * big * big;
                    let factors = [
                        e * e - four * (q[0] * q[0] + q[1] * q[1]),
                        2.0 * e * qd - 2.0 * four * (q[0] * d[0] + q[1] * d[1]),
                        2.0 * e + qd * qd - four * (d[0] * d[0] + d[1] * d[1]),
                        2.0 * qd,
                        1.0,
                    ];
                    let roots = sign_changes(&factors, -reach, reach);
                    roots.as_slice().iter().for_each(|k| keep(k * size));
                }
            }
        }
        found
    }
}

/// Solves a x² + 2 b x + c = 0. It gives nothing when there is no change of
/// sign.
fn quadratic(a: f64, b: f64, c: f64) -> [Option<f64>; 2] {
    let inside = b * b - a * c;
    if inside <= 0.0 {
        return [None, None];
    }
    // With the same sign, the sum loses no digits.
    let q = -(b + inside.sqrt().copysign(b));
    let [first, second] = [q / a, c / q];
    [first, second].map(|x| Some(x).filter(|x| x.is_finite()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Uniform;

    fn surfaces() -> Vec<Surface> {
        let frame = Frame::new([0.3, -1.0, 2.0], [0.2, 0.5, 1.0], [1.0, 0.1, 0.3]).unwrap();
        let (sin, cos) = sin_cos_turn(0.07);
        [
            Kind::Plane,
            Kind::Cylinder { radius: 1.3 },
            Kind::Cone {
                radius: 1.1,
                sin,
                cos,
            },
            Kind::Sphere { radius: 1.7 },
            Kind::Torus {
                major: 1.5,
                minor: 0.4,
            },
        ]
        .map(|kind| Surface { frame, kind })
        .to_vec()
    }

    #[test]
    fn turns_are_right() {
        for i in 0..100_000 {
            let part = f64::from(i) / 1e5;
            let (sin, cos) = sin_cos_turn(part);
            let away = turn_of(3.0 * cos, 3.0 * sin) - part;
            assert!((away - away.round()).abs() < 3e-16, "{part}: {away}");
        }
        assert_eq!(turn_of(1.0, 0.0), 0.0);
        assert!(turn_of(1.0, -1e-300) < 1.0);
    }

    #[test]
    fn coordinates_go_both_ways() {
        let mut random = Uniform::new(1, 0);
        for surface in surfaces() {
            for _ in 0..1000 {
                let place = [random.unit(), 0.9 * random.unit()];
                let p = surface.at(place);
                let found = surface.coordinates(p);
                for i in 0..2 {
                    assert!((found[i] - place[i]).abs() < 1e-14, "{surface:?}");
                }
                assert!(surface.distance(surface.frame.to_global(p)) < 1e-14);
            }
        }
    }

    #[test]
    fn normals_have_t_on_the_left_of_s() {
        for surface in surfaces() {
            let place = [0.3, 0.2];
            let [p, along_s, along_t] =
                [place, [0.3 + 1e-6, 0.2], [0.3, 0.2 + 1e-6]].map(|place| surface.at(place));
            let side = cross(minus(along_s, p), minus(along_t, p));
            let normal = surface.normal(p);
            assert!((dot(unit(side), normal) - 1.0).abs() < 1e-9, "{surface:?}");
            // The size of this small piece shows the density too.
            let size = length(side) / 1e-12;
            assert!(
                (size / surface.density(0.2) - 1.0).abs() < 1e-4,
                "{surface:?}"
            );
        }
    }

    #[test]
    fn crossings_are_on_the_surface() {
        let mut random = Uniform::new(2, 0);
        for surface in surfaces() {
            let mut most = 0;
            for _ in 0..2000 {
                let p = [(); 3].map(|()| random.range(-3.0, 3.0));
                let d = unit([(); 3].map(|()| random.range(-1.0, 1.0)));
                let found = surface.crossings(p, d, [-50.0, 50.0]);
                most = most.max(found.as_slice().len());
                for k in found.as_slice() {
                    let q = surface.frame.to_global([0, 1, 2].map(|i| p[i] + k * d[i]));
                    assert!(surface.distance(q) < 1e-11, "{surface:?}");
                }
                if !matches!(surface.kind, Kind::Plane | Kind::Cone { .. }) {
                    assert!(found.as_slice().len() % 2 == 0);
                }
            }
            let expected = match surface.kind {
                Kind::Plane => 1,
                Kind::Torus { .. } => 4,
                _ => 2,
            };
            assert_eq!(most, expected, "{surface:?}");
        }
    }

    #[test]
    fn frames_can_be_undone() {
        let [a, b] = [
            surfaces()[0].frame,
            Frame::new([1.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]).unwrap(),
        ];
        let p = [0.3, 0.7, -2.0];
        let q = a.placed_in(&b).to_global(p);
        let back = a.inverse().to_global(b.to_local(q));
        assert!(length(minus(back, p)) < 1e-14);
    }
}
