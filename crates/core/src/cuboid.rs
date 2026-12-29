use crate::{
    batch,
    even::{self, Part},
    flat::part_at,
    region::{along, box_at, check_distance, product},
    shape::{check_center, check_size},
    Region, Shape, ShapeError, Uniform,
};

/// A box in 3D, with sides along the axes. A cube is a cuboid with equal sizes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cuboid {
    size: [f64; 3],
    center: [f64; 3],
    /// Share of the surface taken by the faces across x, then across x or y.
    face_limits: [f64; 2],
}

impl Cuboid {
    /// Creates a cuboid. Each size must be finite and greater than 0.
    pub fn new(size: [f64; 3], center: [f64; 3]) -> Result<Self, ShapeError> {
        check_size(&size)?;
        check_center(&center)?;
        check_distance(&center, &size)?;
        // Only the proportions matter. Sizes up to 1 keep the areas finite.
        let largest = size[0].max(size[1]).max(size[2]);
        let [x, y, z] = size.map(|s| s / largest);
        let areas = [y * z, x * z, x * y];
        let total = areas[0] + areas[1] + areas[2];
        Ok(Self {
            size,
            center,
            face_limits: [areas[0] / total, (areas[0] + areas[1]) / total],
        })
    }

    /// The length of each side.
    pub fn size(&self) -> [f64; 3] {
        self.size
    }

    /// The center.
    pub fn center(&self) -> [f64; 3] {
        self.center
    }

    /// For the GPU crate, which must pick the same face as this crate.
    #[doc(hidden)]
    pub fn face_limits(&self) -> [f64; 2] {
        self.face_limits
    }

    /// Places a point from the unit cube, centered on 0, in the cuboid.
    #[inline(always)]
    fn at(&self, unit: [f64; 3]) -> [f64; 3] {
        [0, 1, 2].map(|i| self.center[i] + self.size[i] * unit[i])
    }

    #[inline(always)]
    fn inside(&self, numbers: [f64; 3]) -> [f64; 3] {
        self.at(numbers.map(|v| v - 0.5))
    }

    /// Large faces must get more points than small faces.
    #[inline(always)]
    fn on_surface(&self, [pick, x, y, z]: [f64; 4]) -> [f64; 3] {
        let [x, y, z] = [x - 0.5, y - 0.5, z - 0.5];
        self.at(if pick < self.face_limits[0] {
            [0.5f64.copysign(x), y, z]
        } else if pick < self.face_limits[1] {
            [x, 0.5f64.copysign(y), z]
        } else {
            [x, y, 0.5f64.copysign(z)]
        })
    }
}

impl Shape<3> for Cuboid {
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
        even::fill(out, seed, Part::Interior, |unit| {
            self.at(unit.map(|u| u - 0.5))
        });
    }

    fn fill_surface_even(&self, out: &mut [[f64; 3]], seed: u64) {
        even::fill(out, seed, Part::Surface, |[u, v, _]| {
            // The 4 sides make a belt. The top and the bottom are its two ends.
            let [x, y] = self.face_limits;
            let [x, y, z] = [x / 2.0, (y - x) / 2.0, (1.0 - y) / 2.0];
            let limits = [z, z + y, z + y + x, z + 2.0 * y + x, 1.0 - z, 1.0];
            let (face, t) = even::pick(&limits, u);
            let (t, v) = (t - 0.5, v - 0.5);
            self.at(match face {
                0 => [t, v, -0.5],
                1 => [t, -0.5, v],
                2 => [0.5, t, v],
                3 => [-t, 0.5, v],
                4 => [-0.5, -t, v],
                _ => [t, v, 0.5],
            })
        });
    }
}

impl Region<3> for Cuboid {
    fn contains(&self, p: [f64; 3]) -> bool {
        (0..3).all(|i| (p[i] - self.center[i]).abs() <= self.size[i] / 2.0)
    }

    fn bounds(&self) -> [[f64; 3]; 2] {
        box_at(self.center, self.size.map(|s| s / 2.0))
    }

    fn interior_size(&self) -> Option<f64> {
        Some(product(self.size))
    }

    fn surface_size(&self) -> Option<f64> {
        let [x, y, z] = self.size;
        Some(2.0 * (y * z + x * z + x * y))
    }

    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; 3], [f64; 3])> {
        let numbers = random.units();
        let axis = part_at(&self.face_limits, numbers[0]);
        let side = numbers[1 + axis] - 0.5;
        Some((self.on_surface(numbers), along(axis, side)))
    }
}
