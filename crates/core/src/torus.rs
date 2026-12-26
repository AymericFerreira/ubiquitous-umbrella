use std::f64::consts::TAU;

use crate::{
    even::{self, Part},
    math::sin_cos_turn,
    shape::{check_center, check_radius},
    Shape, ShapeError, Uniform,
};

/// A torus in 3D: a tube bent into a ring around the z axis. Its interior is
/// the inside of the tube.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Torus {
    major_radius: f64,
    minor_radius: f64,
    center: [f64; 3],
}

impl Torus {
    /// Creates a torus. The major radius goes from the center of the ring to
    /// the middle of the tube. The minor radius is the radius of the tube.
    ///
    /// Both must be finite and greater than 0. The minor radius must not be
    /// larger than the major radius. If it was, the tube would run into
    /// itself, and some points would be counted twice.
    pub fn new(major_radius: f64, minor_radius: f64, center: [f64; 3]) -> Result<Self, ShapeError> {
        check_radius(major_radius)?;
        check_radius(minor_radius)?;
        check_center(&center)?;
        if minor_radius > major_radius {
            return Err(ShapeError::MinorRadiusTooLarge);
        }
        Ok(Self {
            major_radius,
            minor_radius,
            center,
        })
    }

    /// The distance from the center to the middle of the tube.
    pub fn major_radius(&self) -> f64 {
        self.major_radius
    }

    /// The radius of the tube.
    pub fn minor_radius(&self) -> f64 {
        self.minor_radius
    }

    /// The center.
    pub fn center(&self) -> [f64; 3] {
        self.center
    }

    /// Places a point of the tube. `r` is its distance to the middle of the
    /// tube.
    ///
    /// The outer side of the ring is longer than the inner side. So a point
    /// `out` away from the middle needs a density of 1 + out / major_radius.
    /// To get this, some points move to the mirror place, at `-out`. The
    /// chance to be outside is then (1 + |out| / major_radius) / 2, against
    /// (1 - |out| / major_radius) / 2 inside. No point is thrown away.
    #[inline]
    fn at(&self, r: f64, random: &mut Uniform) -> [f64; 3] {
        let (sin, cos) = sin_cos_turn(random.unit());
        let mut out = r * cos;
        if random.range(-1.0, 1.0) >= out / self.major_radius {
            out = -out;
        }
        let ring = self.major_radius + out;
        let up = r * sin;
        let (sin, cos) = sin_cos_turn(random.unit());
        [
            self.center[0] + ring * cos,
            self.center[1] + ring * sin,
            self.center[2] + up,
        ]
    }

    /// Places an even point of the tube, without the mirror of [`Self::at`].
    ///
    /// The angle x around the tube needs a density of 1 + k cos x, with
    /// k = r / major_radius. So the share up to x is (x + k sin x) / 2π. This
    /// is Kepler's equation for the orbit of a planet. It has no direct
    /// formula, so it is solved step by step.
    #[inline]
    fn at_angle(&self, r: f64, share: f64, turn: f64) -> [f64; 3] {
        let k = r / self.major_radius;
        // The shape is the same above and below, so look at one half. Angles
        // are parts of a full turn.
        let half = share.min(1.0 - share);
        let x = even::solve(0.0, 0.5, half / (1.0 + k), |x| {
            let (sin, cos) = sin_cos_turn(x);
            (x + k * sin / TAU - half, 1.0 + k * cos)
        });
        let (sin, cos) = sin_cos_turn(x);
        let ring = self.major_radius + r * cos;
        let up = (r * sin).copysign(0.5 - share);
        let (sin, cos) = sin_cos_turn(turn);
        [
            self.center[0] + ring * cos,
            self.center[1] + ring * sin,
            self.center[2] + up,
        ]
    }
}

impl Shape<3> for Torus {
    /// Like in a disk, r needs a square root.
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 3] {
        let r = self.minor_radius * random.unit().sqrt();
        self.at(r, random)
    }

    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 3] {
        self.at(self.minor_radius, random)
    }

    fn fill_interior_even(&self, out: &mut [[f64; 3]], seed: u64) {
        even::fill(out, seed, Part::Interior, |[u, v, w]| {
            self.at_angle(self.minor_radius * u.sqrt(), v, w)
        });
    }

    fn fill_surface_even(&self, out: &mut [[f64; 3]], seed: u64) {
        even::fill(out, seed, Part::Surface, |[u, v, _]| {
            self.at_angle(self.minor_radius, u, v)
        });
    }
}
