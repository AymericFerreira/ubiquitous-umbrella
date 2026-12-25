use std::f64::consts::PI;

use crate::{
    flat::minus,
    math::sin_cos_turn,
    region::{box_at, check_distance, length, unit},
    shape::{check_center, check_radius},
    Region, Shape, ShapeError, Uniform,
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
        check_distance(&center, &[2.0 * minor_radius; 3])?;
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

impl Region<3> for Torus {
    fn contains(&self, p: [f64; 3]) -> bool {
        let [x, y, z] = minus(p, self.center);
        // The place in a slice of the tube, for a minor radius of 1.
        let out = (length([x, y]) - self.major_radius) / self.minor_radius;
        let up = z / self.minor_radius;
        out * out + up * up <= 1.0
    }

    fn bounds(&self) -> [[f64; 3]; 2] {
        let wide = self.major_radius + self.minor_radius;
        box_at(self.center, [wide, wide, self.minor_radius])
    }

    /// Pappus: the area of a slice, times the length of the middle of the tube.
    fn interior_size(&self) -> Option<f64> {
        let slice = PI * self.minor_radius * self.major_radius * self.minor_radius;
        Some(2.0 * PI * slice)
    }

    fn surface_size(&self) -> Option<f64> {
        Some(4.0 * PI * PI * self.major_radius * self.minor_radius)
    }

    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; 3], [f64; 3])> {
        let p = self.surface_point(random);
        let [x, y, z] = minus(p, self.center);
        let [cos, sin] = unit([x, y]);
        let [out, up] = unit([length([x, y]) - self.major_radius, z]);
        Some((p, [out * cos, out * sin, up]))
    }
}
