use crate::{
    even::{self, Part},
    math::sin_cos_turn,
    shape::{check_center, check_radius},
    Shape, ShapeError, Uniform,
};

/// A disk in 2D. Its boundary is the circle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Disk {
    radius: f64,
    center: [f64; 2],
}

impl Disk {
    /// Creates a disk. The radius must be finite and greater than 0.
    pub fn new(radius: f64, center: [f64; 2]) -> Result<Self, ShapeError> {
        check_radius(radius)?;
        check_center(&center)?;
        Ok(Self { radius, center })
    }

    /// The radius.
    pub fn radius(&self) -> f64 {
        self.radius
    }

    /// The center.
    pub fn center(&self) -> [f64; 2] {
        self.center
    }

    #[inline]
    fn at(&self, r: f64, turn: f64) -> [f64; 2] {
        let (sin, cos) = sin_cos_turn(turn);
        [self.center[0] + r * cos, self.center[1] + r * sin]
    }
}

impl Shape<2> for Disk {
    /// The area inside radius r grows like r², so r needs a square root.
    /// Without it, too many points are near the center.
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 2] {
        let r = self.radius * random.unit().sqrt();
        self.at(r, random.unit())
    }

    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 2] {
        self.at(self.radius, random.unit())
    }

    fn fill_interior_even(&self, out: &mut [[f64; 2]], seed: u64) {
        even::fill(out, seed, Part::Interior, |[u, v, _]| {
            self.at(self.radius * u.sqrt(), v)
        });
    }

    fn fill_surface_even(&self, out: &mut [[f64; 2]], seed: u64) {
        even::fill(out, seed, Part::Surface, |[u, _, _]| {
            self.at(self.radius, u)
        });
    }
}
