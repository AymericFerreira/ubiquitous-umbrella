use std::f64::consts::PI;

use crate::{
    batch,
    even::{self, Part},
    flat::minus,
    math::{cube_root, length, sin_cos_turn},
    region::{along, box_at, check_distance, unit},
    shape::{check_center, check_height, check_radius},
    Region, Shape, ShapeError, Uniform,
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
        check_distance(&center, &[2.0 * radius, 2.0 * radius, height])?;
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
        batch::fill(self, random, out, Self::inside);
    }

    fn surface_points(&self, random: &mut Uniform, out: &mut [[f64; 3]]) {
        batch::fill(self, random, out, Self::on_surface);
    }

    fn fill_interior_even(&self, out: &mut [[f64; 3]], seed: u64) {
        even::fill(out, seed, Part::Interior, |[u, v, w]| {
            let from_tip = cube_root(u);
            self.at(self.radius * from_tip * v.sqrt(), w, 0.5 - from_tip)
        });
    }

    fn fill_surface_even(&self, out: &mut [[f64; 3]], seed: u64) {
        even::fill(out, seed, Part::Surface, |[u, v, _]| {
            // From the tip down to the rim, then to the middle of the base.
            let (part, t) = even::pick(&[self.side, 1.0], u);
            if part == 0 {
                let share = t.sqrt();
                self.at(self.radius * share, v, 0.5 - share)
            } else {
                self.at(self.radius * (1.0 - t).sqrt(), v, -0.5)
            }
        });
    }
}

impl Region<3> for Cone {
    fn contains(&self, p: [f64; 3]) -> bool {
        let [x, y, z] = minus(p, self.center);
        // The radius of a slice grows like the distance to the tip.
        let from_tip = 0.5 - z / self.height;
        let [x, y] = [x, y].map(|v| v / self.radius);
        (0.0..=1.0).contains(&from_tip) && x * x + y * y <= from_tip * from_tip
    }

    fn bounds(&self) -> [[f64; 3]; 2] {
        box_at(self.center, [self.radius, self.radius, self.height / 2.0])
    }

    fn interior_size(&self) -> Option<f64> {
        Some(PI / 3.0 * self.radius * self.height * self.radius)
    }

    fn surface_size(&self) -> Option<f64> {
        let slope = length([self.radius, self.height]);
        Some(PI * self.radius * (self.radius + slope))
    }

    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; 3], [f64; 3])> {
        let numbers = random.units();
        let p = self.on_surface(numbers);
        let normal = if numbers[0] < self.side {
            // Going out by the height goes up by the radius.
            let [x, y, _] = minus(p, self.center);
            let [x, y] = unit([x, y]);
            let [out, up] = unit([self.height, self.radius]);
            [x * out, y * out, up]
        } else {
            along(2, -1.0)
        };
        Some((p, normal))
    }
}
