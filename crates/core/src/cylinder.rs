use std::f64::consts::{PI, TAU};

use crate::{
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

    /// Returns a point of the surface, and tells if it is on the side.
    #[inline]
    fn on_surface(&self, random: &mut Uniform) -> ([f64; 3], bool) {
        let on_side = random.unit() < self.side;
        let turn = random.unit();
        let level = random.range(-0.5, 0.5);
        let r = self.radius * random.unit().sqrt();
        let p = if on_side {
            self.at(self.radius, turn, level)
        } else {
            self.at(r, turn, 0.5f64.copysign(level))
        };
        (p, on_side)
    }

    /// `level` goes from -0.5 at the bottom to 0.5 at the top.
    #[inline]
    fn at(&self, r: f64, turn: f64, level: f64) -> [f64; 3] {
        let (sin, cos) = sin_cos_turn(turn);
        [
            self.center[0] + r * cos,
            self.center[1] + r * sin,
            self.center[2] + self.height * level,
        ]
    }
}

impl Shape<3> for Cylinder {
    /// Like in a disk, r needs a square root.
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 3] {
        let r = self.radius * random.unit().sqrt();
        self.at(r, random.unit(), random.range(-0.5, 0.5))
    }

    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 3] {
        self.on_surface(random).0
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
        let (p, on_side) = self.on_surface(random);
        let [x, y, z] = minus(p, self.center);
        let normal = if on_side {
            let [x, y] = unit([x, y]);
            [x, y, 0.0]
        } else {
            along(2, z)
        };
        Some((p, normal))
    }
}
