use std::f64::consts::{PI, TAU};

use crate::{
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

    /// Returns a point of the cylinder part, at distance `r` from the axis.
    #[inline]
    fn on_cylinder(&self, r: f64, turn: f64, level: f64) -> [f64; 3] {
        self.at(r, turn, self.height / 2.0 * level)
    }

    /// Returns a point of the half balls, at distance `r` from the middle of
    /// its ball. The ball is cut in two halves, and each one moves to its end.
    ///
    /// Like for a sphere, the height in the ball is uniform.
    #[inline]
    fn on_balls(&self, r: f64, turn: f64, level: f64) -> [f64; 3] {
        let ring = (1.0 - level * level).sqrt();
        let end = (self.height / 2.0).copysign(level);
        self.at(r * ring, turn, end + r * level)
    }

    #[inline]
    fn at(&self, r: f64, turn: f64, z: f64) -> [f64; 3] {
        let (sin, cos) = sin_cos_turn(turn);
        [
            self.center[0] + r * cos,
            self.center[1] + r * sin,
            self.center[2] + z,
        ]
    }
}

impl Shape<3> for Capsule {
    /// Like in a cylinder and in a sphere, r needs a square root in the
    /// cylinder part and a cube root in the half balls.
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 3] {
        let in_cylinder = random.unit() < self.cylinder_volume;
        let share = random.unit();
        let turn = random.unit();
        let level = random.range(-1.0, 1.0);
        if in_cylinder {
            self.on_cylinder(self.radius * share.sqrt(), turn, level)
        } else {
            self.on_balls(self.radius * cube_root(share), turn, level)
        }
    }

    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 3] {
        let on_cylinder = random.unit() < self.cylinder_surface;
        let turn = random.unit();
        let level = random.range(-1.0, 1.0);
        if on_cylinder {
            self.on_cylinder(self.radius, turn, level)
        } else {
            self.on_balls(self.radius, turn, level)
        }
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
