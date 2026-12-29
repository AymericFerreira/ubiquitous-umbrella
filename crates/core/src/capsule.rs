use std::f64::consts::{PI, TAU};

use crate::{
    batch,
    even::{self, Part},
    flat::minus,
    math::{cube_root, sin_cos_turn},
    region::{box_at, check_distance, unit},
    shape::{check_center, check_height, check_radius},
    Region, Shape, ShapeError, Uniform,
};

/// A capsule in 3D, with its axis along z: a cylinder with a half ball on
/// each end.
///
/// `height` is the length of the cylinder part only, between the two half
/// balls. So the total length is `height + 2 * radius`. The center is in the
/// middle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Capsule {
    radius: f64,
    height: f64,
    center: [f64; 3],
    /// Share of the volume taken by the cylinder part.
    cylinder_volume: f64,
    /// Share of the surface taken by the side of the cylinder part.
    cylinder_surface: f64,
}

impl Capsule {
    /// Creates a capsule. The radius and the height of the cylinder part must
    /// be finite and greater than 0.
    pub fn new(radius: f64, height: f64, center: [f64; 3]) -> Result<Self, ShapeError> {
        check_radius(radius)?;
        check_height(height)?;
        check_center(&center)?;
        check_distance(&center, &[2.0 * radius; 3])?;
        // The cylinder part has a volume of πr²h and a side of 2πrh. The two
        // half balls have a volume of 4πr³/3 and a surface of 4πr².
        let ratio = radius / height;
        Ok(Self {
            radius,
            height,
            center,
            cylinder_volume: 1.0 / (1.0 + 4.0 / 3.0 * ratio),
            cylinder_surface: 1.0 / (1.0 + 2.0 * ratio),
        })
    }

    /// The radius.
    pub fn radius(&self) -> f64 {
        self.radius
    }

    /// The height of the cylinder part, without the half balls.
    pub fn height(&self) -> f64 {
        self.height
    }

    /// The center.
    pub fn center(&self) -> [f64; 3] {
        self.center
    }

    /// For the GPU crate, which must pick the same part as this crate.
    #[doc(hidden)]
    pub fn cylinder_volume(&self) -> f64 {
        self.cylinder_volume
    }

    /// For the GPU crate, which must pick the same part as this crate.
    #[doc(hidden)]
    pub fn cylinder_surface(&self) -> f64 {
        self.cylinder_surface
    }

    /// Goes from the nearest point of the axis, between the centers of the two
    /// balls, to a point.
    fn axis_to(&self, p: [f64; 3]) -> [f64; 3] {
        let [x, y, z] = minus(p, self.center);
        let half = self.height / 2.0;
        [x, y, z - z.clamp(-half, half)]
    }

    /// Returns the distance to the axis and the height of a point of the
    /// cylinder part, at distance `r` from the axis.
    #[inline(always)]
    fn on_cylinder(&self, r: f64, level: f64) -> (f64, f64) {
        (r, self.height / 2.0 * level)
    }

    /// The same for a point of the half balls, at distance `r` from the middle
    /// of its ball. The ball is cut in two halves, and each one moves to its
    /// end.
    ///
    /// Like for a sphere, the height in the ball is uniform.
    #[inline(always)]
    fn on_balls(&self, r: f64, level: f64) -> (f64, f64) {
        let ring = (1.0 - level * level).sqrt();
        let end = (self.height / 2.0).copysign(level);
        (r * ring, end + r * level)
    }

    /// Same, but `r` is the distance to the axis, as if the cut was as wide
    /// as the cylinder.
    #[inline]
    fn on_balls_cut(&self, r: f64, level: f64) -> (f64, f64) {
        let ring = (1.0 - level * level).sqrt();
        let end = (self.height / 2.0).copysign(level);
        (r * ring, end + self.radius * level)
    }

    #[inline(always)]
    fn at(&self, r: f64, turn: f64, z: f64) -> [f64; 3] {
        let (sin, cos) = sin_cos_turn(turn);
        [
            self.center[0] + r * cos,
            self.center[1] + r * sin,
            self.center[2] + z,
        ]
    }

    /// Like in a cylinder and in a sphere, r needs a square root in the
    /// cylinder part and a cube root in the half balls.
    #[inline(always)]
    fn inside(&self, [pick, share, turn, level]: [f64; 4]) -> [f64; 3] {
        let level = 2.0 * level - 1.0;
        let (r, z) = if pick < self.cylinder_volume {
            self.on_cylinder(self.radius * share.sqrt(), level)
        } else {
            self.on_balls(self.radius * cube_root(share), level)
        };
        self.at(r, turn, z)
    }

    #[inline(always)]
    fn on_surface(&self, [pick, turn, level]: [f64; 3]) -> [f64; 3] {
        let level = 2.0 * level - 1.0;
        let (r, z) = if pick < self.cylinder_surface {
            self.on_cylinder(self.radius, level)
        } else {
            self.on_balls(self.radius, level)
        };
        self.at(r, turn, z)
    }
}

impl Shape<3> for Capsule {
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
            // From the lowest point to the highest one. At each level, the
            // cut is a disk.
            let end = (1.0 - self.cylinder_volume) / 2.0;
            let (part, t) = even::pick(&[end, end + self.cylinder_volume, 1.0], u);
            let r = self.radius * v.sqrt();
            let (r, z) = match part {
                0 => self.on_balls_cut(r, -even::half_ball_height(1.0 - t)),
                1 => self.on_cylinder(r, 2.0 * t - 1.0),
                _ => self.on_balls_cut(r, even::half_ball_height(t)),
            };
            self.at(r, w, z)
        });
    }

    fn fill_surface_even(&self, out: &mut [[f64; 3]], seed: u64) {
        even::fill(out, seed, Part::Surface, |[u, v, _]| {
            // Archimedes: a slice of a ball has the same area as a slice of
            // the cylinder around it. So all the levels are equal.
            let end = (1.0 - self.cylinder_surface) / 2.0;
            let (part, t) = even::pick(&[end, end + self.cylinder_surface, 1.0], u);
            let (r, z) = match part {
                0 => self.on_balls(self.radius, -(1.0 - t)),
                1 => self.on_cylinder(self.radius, 2.0 * t - 1.0),
                _ => self.on_balls(self.radius, t),
            };
            self.at(r, v, z)
        });
    }
}

impl Region<3> for Capsule {
    fn contains(&self, p: [f64; 3]) -> bool {
        let [x, y, z] = self.axis_to(p).map(|v| v / self.radius);
        x * x + y * y + z * z <= 1.0
    }

    fn bounds(&self) -> [[f64; 3]; 2] {
        let top = self.height / 2.0 + self.radius;
        box_at(self.center, [self.radius, self.radius, top])
    }

    fn interior_size(&self) -> Option<f64> {
        let height = self.height + 4.0 / 3.0 * self.radius;
        Some(PI * self.radius * height * self.radius)
    }

    fn surface_size(&self) -> Option<f64> {
        Some(TAU * self.radius * (self.height + 2.0 * self.radius))
    }

    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; 3], [f64; 3])> {
        let p = self.surface_point(random);
        Some((p, unit(self.axis_to(p))))
    }
}
