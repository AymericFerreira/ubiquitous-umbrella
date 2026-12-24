use std::f64::consts::TAU;

use crate::{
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
        let (sin, cos) = random.range(0.0, TAU).sin_cos();
        let mut out = r * cos;
        if random.range(-1.0, 1.0) >= out / self.major_radius {
            out = -out;
        }
        let ring = self.major_radius + out;
        let up = r * sin;
        let (sin, cos) = random.range(0.0, TAU).sin_cos();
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
}
