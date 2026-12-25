use std::f64::consts::PI;

use crate::{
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
    #[inline]
    fn at_distance(&self, r: f64, random: &mut Uniform) -> [f64; 3] {
        let height = random.range(-1.0, 1.0);
        let ring = (1.0 - height * height).sqrt();
        let (sin, cos) = sin_cos_turn(random.unit());
        [
            self.center[0] + r * ring * cos,
            self.center[1] + r * ring * sin,
            self.center[2] + r * height,
        ]
    }
}

impl Shape<3> for Sphere {
    /// The volume inside radius r grows like r³, so r needs a cube root.
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 3] {
        let r = self.radius * cube_root(random.unit());
        self.at_distance(r, random)
    }

    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 3] {
        self.at_distance(self.radius, random)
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
