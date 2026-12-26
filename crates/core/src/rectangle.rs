use crate::{
    even::{self, Part},
    shape::{check_center, check_size},
    Shape, ShapeError, Uniform,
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
    #[inline]
    fn at(&self, unit: [f64; 2]) -> [f64; 2] {
        [0, 1].map(|i| self.center[i] + self.size[i] * unit[i])
    }
}

impl Shape<2> for Rectangle {
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 2] {
        self.at([random.range(-0.5, 0.5), random.range(-0.5, 0.5)])
    }

    /// Long sides must get more points than short sides.
    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 2] {
        let fixed_axis = if random.unit() < self.along_x { 1 } else { 0 };
        let mut unit = [random.range(-0.5, 0.5), random.range(-0.5, 0.5)];
        unit[fixed_axis] = 0.5f64.copysign(unit[fixed_axis]);
        self.at(unit)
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
