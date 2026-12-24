use std::f64::consts::TAU;

use crate::{
    shape::{check_center, check_height, check_radius},
    Shape, ShapeError, Uniform,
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
    #[inline]
    fn at(&self, r: f64, angle: f64, level: f64) -> [f64; 3] {
        let (sin, cos) = angle.sin_cos();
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
        self.at(r, random.range(0.0, TAU), random.range(-0.5, 0.5))
    }

    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 3] {
        let on_side = random.unit() < self.side;
        let angle = random.range(0.0, TAU);
        let level = random.range(-0.5, 0.5);
        let r = self.radius * random.unit().sqrt();
        if on_side {
            self.at(self.radius, angle, level)
        } else {
            self.at(r, angle, 0.5f64.copysign(level))
        }
    }
}
