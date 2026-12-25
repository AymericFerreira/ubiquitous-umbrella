use crate::{
    batch,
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
        batch::fill(random, out, |numbers| self.inside(numbers));
    }

    fn surface_points(&self, random: &mut Uniform, out: &mut [[f64; 3]]) {
        batch::fill(random, out, |numbers| self.on_surface(numbers));
    }
}
