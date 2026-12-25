use crate::{
    batch,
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
    #[inline(always)]
    fn at(&self, r: f64, [tube_turn, mirror, turn]: [f64; 3]) -> [f64; 3] {
        let (sin, cos) = sin_cos_turn(tube_turn);
        let out = r * cos;
        let stays = 2.0 * mirror - 1.0 < out / self.major_radius;
        let out = if stays { out } else { -out };
        let ring = self.major_radius + out;
        let up = r * sin;
        let (sin, cos) = sin_cos_turn(turn);
        [
            self.center[0] + ring * cos,
            self.center[1] + ring * sin,
            self.center[2] + up,
        ]
    }

    /// Like in a disk, r needs a square root.
    #[inline(always)]
    fn inside(&self, [share, tube_turn, mirror, turn]: [f64; 4]) -> [f64; 3] {
        let r = self.minor_radius * share.sqrt();
        self.at(r, [tube_turn, mirror, turn])
    }

    #[inline(always)]
    fn on_surface(&self, numbers: [f64; 3]) -> [f64; 3] {
        self.at(self.minor_radius, numbers)
    }
}

impl Shape<3> for Torus {
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 3] {
        self.inside(random.units())
    }

    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 3] {
        self.on_surface(random.units())
    }

    fn interior_points(&self, random: &mut Uniform, out: &mut [[f64; 3]]) {
        batch::fill(random, out, |numbers| self.inside(numbers));
    }

    fn surface_points(&self, random: &mut Uniform, out: &mut [[f64; 3]]) {
        batch::fill(random, out, |numbers| self.on_surface(numbers));
    }
}
