use crate::{
    even::{self, Part},
    math::{cube_root, sin_cos_turn},
    shape::{check_center, check_radius},
    Shape, ShapeError, Uniform,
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
        self.at_height(r, height, random.unit())
    }

    /// `height` goes from -1 to 1, and `turn` from 0 to 1.
    #[inline]
    fn at_height(&self, r: f64, height: f64, turn: f64) -> [f64; 3] {
        let ring = (1.0 - height * height).sqrt();
        let (sin, cos) = sin_cos_turn(turn);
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

    fn fill_interior_even(&self, out: &mut [[f64; 3]], seed: u64) {
        even::fill(out, seed, Part::Interior, |[u, v, w]| {
            self.at_height(self.radius * cube_root(u), 2.0 * v - 1.0, w)
        });
    }

    fn fill_surface_even(&self, out: &mut [[f64; 3]], seed: u64) {
        even::fill(out, seed, Part::Surface, |[u, v, _]| {
            self.at_height(self.radius, 2.0 * u - 1.0, v)
        });
    }
}
