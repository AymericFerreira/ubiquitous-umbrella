use crate::{
    batch,
    even::{self, Part},
    region::{along, box_at, check_distance},
    shape::{check_center, check_size},
    Region, Shape, ShapeError, Uniform,
};

/// A rectangle in 2D, with sides along the axes. Its boundary is the outline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    size: [f64; 2],
    center: [f64; 2],
    /// Share of the outline taken by the two sides along x.
    along_x: f64,
}

impl Rectangle {
    /// Creates a rectangle. Each size must be finite and greater than 0.
    pub fn new(size: [f64; 2], center: [f64; 2]) -> Result<Self, ShapeError> {
        check_size(&size)?;
        check_center(&center)?;
        check_distance(&center, &size)?;
        let along_x = 1.0 / (1.0 + size[1] / size[0]);
        Ok(Self {
            size,
            center,
            along_x,
        })
    }

    /// The length of each side.
    pub fn size(&self) -> [f64; 2] {
        self.size
    }

    /// The center.
    pub fn center(&self) -> [f64; 2] {
        self.center
    }

    /// For the GPU crate, which must pick the same side as this crate.
    #[doc(hidden)]
    pub fn along_x(&self) -> f64 {
        self.along_x
    }

    /// Places a point from the unit square, centered on 0, in the rectangle.
    #[inline(always)]
    fn at(&self, unit: [f64; 2]) -> [f64; 2] {
        [0, 1].map(|i| self.center[i] + self.size[i] * unit[i])
    }

    #[inline(always)]
    fn inside(&self, numbers: [f64; 2]) -> [f64; 2] {
        self.at(numbers.map(|v| v - 0.5))
    }

    /// Long sides must get more points than short sides.
    #[inline(always)]
    fn on_surface(&self, [pick, x, y]: [f64; 3]) -> [f64; 2] {
        let [x, y] = [x - 0.5, y - 0.5];
        self.at(if pick < self.along_x {
            [x, 0.5f64.copysign(y)]
        } else {
            [0.5f64.copysign(x), y]
        })
    }
}

impl Shape<2> for Rectangle {
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 2] {
        self.inside(random.units())
    }

    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 2] {
        self.on_surface(random.units())
    }

    fn interior_points(&self, random: &mut Uniform, out: &mut [[f64; 2]]) {
        batch::fill(self, random, out, Self::inside);
    }

    fn surface_points(&self, random: &mut Uniform, out: &mut [[f64; 2]]) {
        batch::fill(self, random, out, Self::on_surface);
    }

    fn fill_interior_even(&self, out: &mut [[f64; 2]], seed: u64) {
        even::fill(out, seed, Part::Interior, |[u, v, _]| {
            self.at([u - 0.5, v - 0.5])
        });
    }

    fn fill_surface_even(&self, out: &mut [[f64; 2]], seed: u64) {
        even::fill(out, seed, Part::Surface, |[u, _, _]| {
            // Once around the outline.
            let limits = [self.along_x / 2.0, 0.5, 0.5 + self.along_x / 2.0, 1.0];
            let (side, t) = even::pick(&limits, u);
            let t = t - 0.5;
            self.at([[t, -0.5], [0.5, t], [-t, 0.5], [-0.5, -t]][side])
        });
    }
}

impl Region<2> for Rectangle {
    fn contains(&self, p: [f64; 2]) -> bool {
        (0..2).all(|i| (p[i] - self.center[i]).abs() <= self.size[i] / 2.0)
    }

    fn bounds(&self) -> [[f64; 2]; 2] {
        box_at(self.center, self.size.map(|s| s / 2.0))
    }

    fn interior_size(&self) -> Option<f64> {
        Some(self.size[0] * self.size[1])
    }

    fn surface_size(&self) -> Option<f64> {
        Some(2.0 * (self.size[0] + self.size[1]))
    }

    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; 2], [f64; 2])> {
        let numbers = random.units();
        let axis = if numbers[0] < self.along_x { 1 } else { 0 };
        let side = numbers[1 + axis] - 0.5;
        Some((self.on_surface(numbers), along(axis, side)))
    }
}
