use crate::{
    batch,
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

    #[inline(always)]
    fn at(&self, r: f64, turn: f64) -> [f64; 2] {
        let (sin, cos) = sin_cos_turn(turn);
        [self.center[0] + r * cos, self.center[1] + r * sin]
    }

    /// The area inside radius r grows like r², so r needs a square root.
    /// Without it, too many points are near the center.
    #[inline(always)]
    fn inside(&self, [share, turn]: [f64; 2]) -> [f64; 2] {
        self.at(self.radius * share.sqrt(), turn)
    }

    #[inline(always)]
    fn on_surface(&self, [turn]: [f64; 1]) -> [f64; 2] {
        self.at(self.radius, turn)
    }
}

impl Shape<2> for Disk {
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 2] {
        self.inside(random.units())
    }

    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 2] {
        self.on_surface(random.units())
    }

    fn interior_points(&self, random: &mut Uniform, out: &mut [[f64; 2]]) {
        batch::fill(random, out, |numbers| self.inside(numbers));
    }

    fn surface_points(&self, random: &mut Uniform, out: &mut [[f64; 2]]) {
        batch::fill(random, out, |numbers| self.on_surface(numbers));
    }
}
