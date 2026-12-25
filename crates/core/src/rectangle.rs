use crate::{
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

    /// Returns a point on the outline of the unit square, and the axis across
    /// its side.
    #[inline]
    fn on_surface(&self, random: &mut Uniform) -> ([f64; 2], usize) {
        let fixed_axis = if random.unit() < self.along_x { 1 } else { 0 };
        let mut unit = [random.range(-0.5, 0.5), random.range(-0.5, 0.5)];
        unit[fixed_axis] = 0.5f64.copysign(unit[fixed_axis]);
        (unit, fixed_axis)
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
        self.at(self.on_surface(random).0)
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
        let (unit, axis) = self.on_surface(random);
        Some((self.at(unit), along(axis, unit[axis])))
    }
}
