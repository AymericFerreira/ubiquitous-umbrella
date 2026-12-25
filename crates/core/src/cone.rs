use crate::{
    batch,
    math::{cube_root, length, sin_cos_turn},
    shape::{check_center, check_height, check_radius},
    Shape, ShapeError, Uniform,
};

/// A cone in 3D, with its axis along z and its tip at the top.
///
/// Its center is at half its height, like for a cylinder. So the base is at
/// `center - height / 2` and the tip is at `center + height / 2`. This is not
/// the center of mass. The surface is the side and the base disk.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cone {
    radius: f64,
    height: f64,
    center: [f64; 3],
    /// Share of the surface taken by the side.
    side: f64,
}

impl Cone {
    /// Creates a cone. The radius of the base and the height must be finite
    /// and greater than 0.
    pub fn new(radius: f64, height: f64, center: [f64; 3]) -> Result<Self, ShapeError> {
        check_radius(radius)?;
        check_height(height)?;
        check_center(&center)?;
        // The side is πrs, where s is the distance from the rim to the tip.
        // The base is πr². So their ratio is s / r.
        let slope = length([1.0, height / radius]);
        Ok(Self {
            radius,
            height,
            center,
            side: 1.0 / (1.0 + 1.0 / slope),
        })
    }

    /// The radius of the base.
    pub fn radius(&self) -> f64 {
        self.radius
    }

    /// The height.
    pub fn height(&self) -> f64 {
        self.height
    }

    /// The middle between the base and the tip.
    pub fn center(&self) -> [f64; 3] {
        self.center
    }

    /// For the GPU crate, which must pick the same part as this crate.
    #[doc(hidden)]
    pub fn side(&self) -> f64 {
        self.side
    }

    /// `level` goes from -0.5 at the base to 0.5 at the tip.
    #[inline(always)]
    fn at(&self, r: f64, turn: f64, level: f64) -> [f64; 3] {
        let (sin, cos) = sin_cos_turn(turn);
        [
            self.center[0] + r * cos,
            self.center[1] + r * sin,
            self.center[2] + self.height * level,
        ]
    }

    /// The part of the cone above a level is a small cone. Its volume grows
    /// like the cube of its height, so the distance to the tip needs a cube
    /// root. Then each slice is a disk, so r needs a square root.
    #[inline(always)]
    fn inside(&self, [above, share, turn]: [f64; 3]) -> [f64; 3] {
        let from_tip = cube_root(above);
        let r = self.radius * from_tip * share.sqrt();
        self.at(r, turn, 0.5 - from_tip)
    }

    /// The area of the side grows like the square of the distance to the tip.
    /// The area of the base grows like r². So both need the same square root.
    #[inline(always)]
    fn on_surface(&self, [pick, share, turn]: [f64; 3]) -> [f64; 3] {
        let share = share.sqrt();
        let level = if pick < self.side { 0.5 - share } else { -0.5 };
        self.at(self.radius * share, turn, level)
    }
}

impl Shape<3> for Cone {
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
