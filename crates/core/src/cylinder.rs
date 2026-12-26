use crate::{
    even::{self, Part},
    math::sin_cos_turn,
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
        let on_side = random.unit() < self.side;
        let turn = random.unit();
        let level = random.range(-0.5, 0.5);
        let r = self.radius * random.unit().sqrt();
        if on_side {
            self.at(self.radius, turn, level)
        } else {
            self.at(r, turn, 0.5f64.copysign(level))
        }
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
