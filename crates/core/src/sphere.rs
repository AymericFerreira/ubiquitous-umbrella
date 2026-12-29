use std::f64::consts::PI;

use crate::{
    batch,
    even::{self, Part},
    flat::{dot, minus},
    math::{cube_root, sin_cos_turn},
    region::{box_at, check_distance, unit},
    shape::{check_center, check_radius},
    Region, Shape, ShapeError, Uniform,
};

/// A sphere in 3D. Its interior is the full ball.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sphere {
    radius: f64,
    center: [f64; 3],
}

impl Sphere {
    /// Creates a sphere. The radius must be finite and greater than 0.
    pub fn new(radius: f64, center: [f64; 3]) -> Result<Self, ShapeError> {
        check_radius(radius)?;
        check_center(&center)?;
        check_distance(&center, &[2.0 * radius; 3])?;
        Ok(Self { radius, center })
    }

    /// The radius.
    pub fn radius(&self) -> f64 {
        self.radius
    }

    /// The center.
    pub fn center(&self) -> [f64; 3] {
        self.center
    }

    /// Returns a uniform point at distance `r` from the center.
    ///
    /// Archimedes: slices of a sphere with the same height have the same
    /// area. So the height is uniform, but the angle from the pole is not.
    #[inline(always)]
    fn at_distance(&self, r: f64, [height, turn]: [f64; 2]) -> [f64; 3] {
        let height = 2.0 * height - 1.0;
        let ring = (1.0 - height * height).sqrt();
        let (sin, cos) = sin_cos_turn(turn);
        [
            self.center[0] + r * ring * cos,
            self.center[1] + r * ring * sin,
            self.center[2] + r * height,
        ]
    }

    /// The volume inside radius r grows like r³, so r needs a cube root.
    #[inline(always)]
    fn inside(&self, [share, height, turn]: [f64; 3]) -> [f64; 3] {
        self.at_distance(self.radius * cube_root(share), [height, turn])
    }

    #[inline(always)]
    fn on_surface(&self, numbers: [f64; 2]) -> [f64; 3] {
        self.at_distance(self.radius, numbers)
    }
}

impl Shape<3> for Sphere {
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 3] {
        self.inside(random.units())
    }

    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 3] {
        self.on_surface(random.units())
    }

    fn interior_points(&self, random: &mut Uniform, out: &mut [[f64; 3]]) {
        batch::fill(self, random, out, Self::inside);
    }

    fn surface_points(&self, random: &mut Uniform, out: &mut [[f64; 3]]) {
        batch::fill(self, random, out, Self::on_surface);
    }

    fn fill_interior_even(&self, out: &mut [[f64; 3]], seed: u64) {
        even::fill(out, seed, Part::Interior, |[u, v, w]| {
            self.inside([u, v, w])
        });
    }

    fn fill_surface_even(&self, out: &mut [[f64; 3]], seed: u64) {
        even::fill(out, seed, Part::Surface, |[u, v, _]| {
            self.at_distance(self.radius, [u, v])
        });
    }
}

impl Region<3> for Sphere {
    fn contains(&self, p: [f64; 3]) -> bool {
        let p = minus(p, self.center).map(|v| v / self.radius);
        dot(p, p) <= 1.0
    }

    fn bounds(&self) -> [[f64; 3]; 2] {
        box_at(self.center, [self.radius; 3])
    }

    fn interior_size(&self) -> Option<f64> {
        Some(4.0 / 3.0 * PI * self.radius * self.radius * self.radius)
    }

    fn surface_size(&self) -> Option<f64> {
        Some(4.0 * PI * self.radius * self.radius)
    }

    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; 3], [f64; 3])> {
        let p = self.surface_point(random);
        Some((p, unit(minus(p, self.center))))
    }
}
