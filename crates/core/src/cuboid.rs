use crate::{
    shape::{check_center, check_size},
    Shape, ShapeError, Uniform,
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
    #[inline]
    fn at(&self, unit: [f64; 3]) -> [f64; 3] {
        [0, 1, 2].map(|i| self.center[i] + self.size[i] * unit[i])
    }
}

#[inline]
fn unit_point(random: &mut Uniform) -> [f64; 3] {
    [
        random.range(-0.5, 0.5),
        random.range(-0.5, 0.5),
        random.range(-0.5, 0.5),
    ]
}

impl Shape<3> for Cuboid {
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 3] {
        self.at(unit_point(random))
    }

    /// Large faces must get more points than small faces.
    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 3] {
        let pick = random.unit();
        let fixed_axis = self.face_limits.iter().filter(|l| pick >= **l).count();
        let mut unit = unit_point(random);
        unit[fixed_axis] = 0.5f64.copysign(unit[fixed_axis]);
        self.at(unit)
    }
}
