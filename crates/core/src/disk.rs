use std::f64::consts::{PI, TAU};

use crate::{
    batch,
    even::{self, Part},
    math::sin_cos_turn,
    region::{box_at, check_distance, unit},
    shape::{check_center, check_radius},
    Region, Shape, ShapeError, Uniform,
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
        check_distance(&center, &[2.0 * radius; 2])?;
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
        batch::fill(self, random, out, Self::inside);
    }

    fn surface_points(&self, random: &mut Uniform, out: &mut [[f64; 2]]) {
        batch::fill(self, random, out, Self::on_surface);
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

impl Region<2> for Disk {
    fn contains(&self, p: [f64; 2]) -> bool {
        let [x, y] = [0, 1].map(|i| (p[i] - self.center[i]) / self.radius);
        x * x + y * y <= 1.0
    }

    fn bounds(&self) -> [[f64; 2]; 2] {
        box_at(self.center, [self.radius; 2])
    }

    fn interior_size(&self) -> Option<f64> {
        Some(PI * self.radius * self.radius)
    }

    fn surface_size(&self) -> Option<f64> {
        Some(TAU * self.radius)
    }

    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; 2], [f64; 2])> {
        let p = self.surface_point(random);
        Some((p, unit([0, 1].map(|i| p[i] - self.center[i]))))
    }
}
