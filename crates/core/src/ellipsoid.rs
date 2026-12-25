use crate::{
    batch::{self, Formula},
    math::{cube_root, sin_cos_turn},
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
    /// Picks the first law, or the axis x or y of the second one.
    law_limits: [f64; 3],
    /// Mean of the squared area factor, on the sphere.
    mean_square: f64,
}

impl Ellipsoid {
    /// Creates an ellipsoid from its radii along x, y and z. Each radius must
    /// be finite and greater than 0.
    pub fn new(radii: [f64; 3], center: [f64; 3]) -> Result<Self, ShapeError> {
        check_radii(&radii)?;
        check_center(&center)?;
        let smallest = radii[0].min(radii[1]).min(radii[2]);
        let ratios = radii.map(|r| smallest / r);
        let squares = ratios.map(|r| r * r);
        let mean_square = (squares[0] + squares[1] + squares[2]) / 3.0;
        // The candidates follow the factor squared, plus its mean. This is
        // the sum of a constant and of one term per axis. See `candidate`.
        let least = squares[0].min(squares[1]).min(squares[2]);
        let [x, y, _] = squares.map(|s| (s - least) / 3.0);
        let constant = mean_square + least;
        let total = 2.0 * mean_square;
        Ok(Self {
            radii,
            center,
            ratios,
            law_limits: [constant, constant + x, constant + x + y].map(|l| l / total),
            mean_square,
        })
    }

    /// The radii along x, y and z.
    pub fn radii(&self) -> [f64; 3] {
        self.radii
    }

    /// The center.
    pub fn center(&self) -> [f64; 3] {
        self.center
    }

    /// For the GPU crate, which must make the same choices as this crate.
    #[doc(hidden)]
    pub fn ratios(&self) -> [f64; 3] {
        self.ratios
    }

    /// For the GPU crate, which must make the same choices as this crate.
    #[doc(hidden)]
    pub fn law_limits(&self) -> [f64; 3] {
        self.law_limits
    }

    /// For the GPU crate, which must make the same choices as this crate.
    #[doc(hidden)]
    pub fn mean_square(&self) -> f64 {
        self.mean_square
    }

    /// Stretches a point of the unit ball.
    #[inline(always)]
    fn at(&self, unit: [f64; 3]) -> [f64; 3] {
        [0, 1, 2].map(|i| self.center[i] + self.radii[i] * unit[i])
    }

    /// Makes a point, and decides if it stays: when the second result is more
    /// than 0.
    ///
    /// Stretching multiplies a small area by a factor f. In proportion, it is
    /// √(x²a² + y²b² + z²c²), where a, b and c are the `ratios`. So the points
    /// need a density of f. There is no simple direct formula for it.
    ///
    /// But there is one for f² + m, for any number m. The sum x² + y² + z² is
    /// 1, so f² + m is a constant plus one term per axis, like x². Each term
    /// is a law that is easy to follow, and `law_limits` picks one of them.
    ///
    /// Then the point stays with the chance 2f√m / (f² + m). The product with
    /// the density is in proportion to f, as we want. The chance is never
    /// more than 1, because (f - √m)² is never less than 0. It is best when m
    /// is the mean of f²: then at least 86 % of the points stay.
    #[inline(always)]
    fn candidate(&self, [law, height, turn, keep]: [f64; 4]) -> ([f64; 3], f64) {
        let height = 2.0 * height - 1.0;
        let is_even = law < self.law_limits[0];
        // The other laws need a density like the square of the height, so a
        // cube root.
        let root = cube_root(height);
        let [x, y, z] = sphere_point(if is_even { height } else { root }, turn);
        let unit = if is_even || law >= self.law_limits[2] {
            [x, y, z]
        } else if law < self.law_limits[1] {
            [z, x, y]
        } else {
            [y, z, x]
        };
        let [x, y, z] = [0, 1, 2].map(|i| unit[i] * self.ratios[i]);
        let square = x * x + y * y + z * z;
        let margin = 2.0 * (square * self.mean_square).sqrt() - keep * (square + self.mean_square);
        (self.at(unit), margin)
    }

    /// Goes on for a point whose first candidate was refused.
    #[cold]
    fn try_again(&self, mut random: Uniform) -> [f64; 3] {
        loop {
            let (point, margin) = self.candidate(random.units());
            if margin > 0.0 {
                return point;
            }
        }
    }

    /// Stretching multiplies all the small volumes by the same number. So a
    /// stretched uniform ball stays uniform.
    #[inline(always)]
    fn inside(&self, [share, height, turn]: [f64; 3]) -> [f64; 3] {
        let r = cube_root(share);
        self.at(sphere_point(2.0 * height - 1.0, turn).map(|v| r * v))
    }
}

/// [`Ellipsoid::candidate`], for a fast loop.
struct Candidate;

impl Formula<Ellipsoid, 4, ([f64; 3], f64)> for Candidate {
    #[inline(always)]
    fn compute(&self, ellipsoid: &Ellipsoid, numbers: [f64; 4]) -> ([f64; 3], f64) {
        ellipsoid.candidate(numbers)
    }
}

/// Returns the point of the unit sphere at this height and angle.
#[inline(always)]
fn sphere_point(height: f64, turn: f64) -> [f64; 3] {
    let ring = (1.0 - height * height).sqrt();
    let (sin, cos) = sin_cos_turn(turn);
    [ring * cos, ring * sin, height]
}

impl Shape<3> for Ellipsoid {
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 3] {
        self.inside(random.units())
    }

    /// Most points need one candidate. The others go on far away in the
    /// random stream. So the first numbers of each point are at a known
    /// place, and a GPU can compute each point alone.
    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 3] {
        let (point, margin) = self.candidate(random.units());
        if margin > 0.0 {
            point
        } else {
            self.try_again(random.detour())
        }
    }

    fn interior_points(&self, random: &mut Uniform, out: &mut [[f64; 3]]) {
        batch::fill(self, random, out, Self::inside);
    }

    fn surface_points(&self, random: &mut Uniform, out: &mut [[f64; 3]]) {
        batch::fill_or_retry(self, random, out, Candidate, Self::try_again);
    }
}
