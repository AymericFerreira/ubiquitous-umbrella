use std::f64::consts::TAU;

use crate::{
    shape::{check_center, check_radii},
    Shape, ShapeError, Uniform,
};

/// An ellipsoid in 3D, with its axes along x, y and z. Its interior is the
/// full volume.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ellipsoid {
    radii: [f64; 3],
    center: [f64; 3],
    /// The smallest radius divided by each radius.
    ratios: [f64; 3],
}

impl Ellipsoid {
    /// Creates an ellipsoid from its radii along x, y and z. Each radius must
    /// be finite and greater than 0.
    pub fn new(radii: [f64; 3], center: [f64; 3]) -> Result<Self, ShapeError> {
        check_radii(&radii)?;
        check_center(&center)?;
        let smallest = radii[0].min(radii[1]).min(radii[2]);
        Ok(Self {
            radii,
            center,
            ratios: radii.map(|r| smallest / r),
        })
    }

    /// Stretches a point of the unit ball.
    #[inline]
    fn at(&self, unit: [f64; 3]) -> [f64; 3] {
        [0, 1, 2].map(|i| self.center[i] + self.radii[i] * unit[i])
    }
}

/// Returns a uniform point on the unit sphere, like `Sphere` does.
#[inline]
fn unit_sphere_point(random: &mut Uniform) -> [f64; 3] {
    let height = random.range(-1.0, 1.0);
    let ring = (1.0 - height * height).sqrt();
    let (sin, cos) = random.range(0.0, TAU).sin_cos();
    [ring * cos, ring * sin, height]
}

impl Shape<3> for Ellipsoid {
    /// Stretching multiplies all the small volumes by the same number. So a
    /// stretched uniform ball stays uniform.
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 3] {
        let r = random.unit().cbrt();
        self.at(unit_sphere_point(random).map(|v| r * v))
    }

    /// Stretching does not multiply all the small areas by the same number.
    /// So each point is kept with a chance equal to its area factor, divided
    /// by the largest factor.
    ///
    /// There is no simple direct formula. So the number of random numbers
    /// changes from point to point. At least 1 point in 2 is kept: about 1/2
    /// for a very flat ellipsoid, 0.79 for a long needle, all for a sphere.
    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 3] {
        loop {
            let unit = unit_sphere_point(random);
            let [x, y, z] = [0, 1, 2].map(|i| unit[i] * self.ratios[i]);
            let factor = (x * x + y * y + z * z).sqrt();
            if random.unit() < factor {
                return self.at(unit);
            }
        }
    }
}
