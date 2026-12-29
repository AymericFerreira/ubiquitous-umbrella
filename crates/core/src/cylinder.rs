use std::f64::consts::{PI, TAU};

use crate::{
    batch,
    even::{self, Part},
    flat::minus,
    math::sin_cos_turn,
    region::{along, box_at, check_distance, unit},
    shape::{check_center, check_height, check_radius},
    Region, Shape, ShapeError, Uniform,
};

/// A cylinder in 3D, with its axis along z. Its center is at half its height.
/// Its surface is the side and the two end disks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cylinder {
    radius: f64,
    height: f64,
    center: [f64; 3],
    /// Share of the surface taken by the side.
    side: f64,
}

impl Cylinder {
    /// Creates a cylinder. The radius and the height must be finite and
    /// greater than 0.
    pub fn new(radius: f64, height: f64, center: [f64; 3]) -> Result<Self, ShapeError> {
        check_radius(radius)?;
        check_height(height)?;
        check_center(&center)?;
        check_distance(&center, &[2.0 * radius, 2.0 * radius, height])?;
        // The side is 2πrh and the two ends are 2πr². This is their ratio.
        let side = 1.0 / (1.0 + radius / height);
        Ok(Self {
            radius,
            height,
            center,
            side,
        })
    }

    /// The radius.
    pub fn radius(&self) -> f64 {
        self.radius
    }

    /// The height.
    pub fn height(&self) -> f64 {
        self.height
    }

    /// The center.
    pub fn center(&self) -> [f64; 3] {
        self.center
    }

    /// For the GPU crate, which must pick the same part as this crate.
    #[doc(hidden)]
    pub fn side(&self) -> f64 {
        self.side
    }

    /// `level` goes from -0.5 at the bottom to 0.5 at the top.
    #[inline(always)]
    fn at(&self, r: f64, turn: f64, level: f64) -> [f64; 3] {
        let (sin, cos) = sin_cos_turn(turn);
        [
            self.center[0] + r * cos,
            self.center[1] + r * sin,
            self.center[2] + self.height * level,
        ]
    }

    /// Like in a disk, r needs a square root.
    #[inline(always)]
    fn inside(&self, [share, turn, level]: [f64; 3]) -> [f64; 3] {
        self.at(self.radius * share.sqrt(), turn, level - 0.5)
    }

    #[inline(always)]
    fn on_surface(&self, [pick, turn, level, share]: [f64; 4]) -> [f64; 3] {
        let level = level - 0.5;
        let (r_of_end, end) = (self.radius * share.sqrt(), 0.5f64.copysign(level));
        let is_on_side = pick < self.side;
        let r = if is_on_side { self.radius } else { r_of_end };
        self.at(r, turn, if is_on_side { level } else { end })
    }
}

impl Shape<3> for Cylinder {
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
            self.at(self.radius * u.sqrt(), v, w - 0.5)
        });
    }

    fn fill_surface_even(&self, out: &mut [[f64; 3]], seed: u64) {
        even::fill(out, seed, Part::Surface, |[u, v, _]| {
            // From the middle of the bottom, up the side, to the middle of the
            // top. There is no jump on the way.
            let end = (1.0 - self.side) / 2.0;
            let (part, t) = even::pick(&[end, end + self.side, 1.0], u);
            match part {
                0 => self.at(self.radius * t.sqrt(), v, -0.5),
                1 => self.at(self.radius, v, t - 0.5),
                _ => self.at(self.radius * (1.0 - t).sqrt(), v, 0.5),
            }
        });
    }
}

impl Region<3> for Cylinder {
    fn contains(&self, p: [f64; 3]) -> bool {
        let [x, y, z] = minus(p, self.center);
        let [x, y] = [x, y].map(|v| v / self.radius);
        z.abs() <= self.height / 2.0 && x * x + y * y <= 1.0
    }

    fn bounds(&self) -> [[f64; 3]; 2] {
        box_at(self.center, [self.radius, self.radius, self.height / 2.0])
    }

    fn interior_size(&self) -> Option<f64> {
        Some(PI * self.radius * self.height * self.radius)
    }

    fn surface_size(&self) -> Option<f64> {
        Some(TAU * self.radius * (self.height + self.radius))
    }

    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; 3], [f64; 3])> {
        let numbers = random.units();
        let p = self.on_surface(numbers);
        let [x, y, z] = minus(p, self.center);
        let normal = if numbers[0] < self.side {
            let [x, y] = unit([x, y]);
            [x, y, 0.0]
        } else {
            along(2, z)
        };
        Some((p, normal))
    }
}
