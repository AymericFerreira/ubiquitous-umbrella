use std::f64::consts::PI;

use crate::{
    batch::{self, Formula},
    carlson::mean_factor,
    elliptic,
    even::{self, Part},
    flat::{dot, minus, to_limits},
    math::{cube_root, sin_cos_turn},
    region::{box_at, check_distance, product, unit},
    shape::{check_center, check_radii},
    Region, Shape, ShapeError, Uniform,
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
        check_distance(&center, &radii.map(|r| 2.0 * r))?;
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

    /// The surface if the area factor of `candidate` was 1 everywhere: the area
    /// of the unit sphere, times the two largest radii.
    fn largest_surface(&self) -> f64 {
        let [a, b, c] = self.radii;
        let middle = a.min(b).max(a.max(b).min(c));
        4.0 * PI * middle * a.max(b).max(c)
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

    fn fill_interior_even(&self, out: &mut [[f64; 3]], seed: u64) {
        even::fill(out, seed, Part::Interior, |[u, v, w]| {
            let r = cube_root(u);
            self.at(sphere_point(2.0 * v - 1.0, w).map(|c| r * c))
        });
    }

    fn fill_surface_even(&self, out: &mut [[f64; 3]], seed: u64) {
        let surface = EvenSurface::new(self.ratios);
        even::fill(out, seed, Part::Surface, |[u, v, _]| {
            self.at(surface.point(u, v))
        });
    }

    fn interior_points(&self, random: &mut Uniform, out: &mut [[f64; 3]]) {
        batch::fill(self, random, out, Self::inside);
    }

    fn surface_points(&self, random: &mut Uniform, out: &mut [[f64; 3]]) {
        batch::fill_or_retry(self, random, out, Candidate, Self::try_again);
    }
}

impl Region<3> for Ellipsoid {
    fn contains(&self, p: [f64; 3]) -> bool {
        let p = minus(p, self.center);
        let p = [0, 1, 2].map(|i| p[i] / self.radii[i]);
        dot(p, p) <= 1.0
    }

    fn bounds(&self) -> [[f64; 3]; 2] {
        box_at(self.center, self.radii)
    }

    fn interior_size(&self) -> Option<f64> {
        Some(4.0 / 3.0 * PI * product(self.radii))
    }

    /// The area factor of `candidate` changes from place to place, so this
    /// needs its mean on the sphere. There is no simple formula for it.
    fn surface_size(&self) -> Option<f64> {
        let mean = mean_factor(self.ratios.map(|r| r * r));
        Some(self.largest_surface() * mean)
    }

    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; 3], [f64; 3])> {
        let (p, margin) = self.candidate(random.units());
        if margin <= 0.0 {
            return None;
        }
        let from_center = minus(p, self.center);
        let normal = [0, 1, 2].map(|i| from_center[i] / self.radii[i] * self.ratios[i]);
        Some((p, unit(normal)))
    }

    /// The candidates have a density of (f² + m) / 2m on the sphere, and stay
    /// with the chance 2f√m / (f² + m). So f / √m of them stay.
    fn surface_cover(&self) -> f64 {
        self.largest_surface() * self.mean_square.sqrt()
    }
}

/// Turns the unit square into the surface of an ellipsoid, without throwing
/// points away.
///
/// A point of the unit sphere needs a density of √(Σ (ratio * coordinate)²).
/// First the height follows the density of its whole circle. Then the angle
/// follows the density on this circle. Both need elliptic integrals, as in the
/// length of an ellipse.
struct EvenSurface {
    /// The axis of the heights, and the two others.
    axes: [usize; 3],
    ratios: [f64; 3],
    /// Steps of the angle above the equator, from 0 to 0.25 turn.
    steps: Vec<f64>,
    /// Share of the area of the half above, up to each step.
    limits: Vec<f64>,
}

/// Points and weights of Gauss for an integral from -1 to 1.
const GAUSS: [[f64; 2]; 5] = [
    [0.148_874_338_981_631_22, 0.295_524_224_714_752_87],
    [0.433_395_394_129_247_2, 0.269_266_719_309_996_35],
    [0.679_409_568_299_024_4, 0.219_086_362_515_982_04],
    [0.865_063_366_688_984_5, 0.149_451_349_150_580_6],
    [0.973_906_528_517_171_7, 0.066_671_344_308_688_14],
];

impl EvenSurface {
    fn new(ratios: [f64; 3]) -> Self {
        // Heights along the shortest radius, which has the largest ratio.
        // Then the density of the circles changes slowly.
        let top = (0..3).max_by(|i, j| ratios[*i].total_cmp(&ratios[*j]));
        let top = top.unwrap_or(2);
        let axes = [(top + 1) % 3, (top + 2) % 3, top];
        let mut surface = Self {
            axes,
            ratios: axes.map(|i| ratios[i]),
            steps: vec![0.0],
            limits: Vec::new(),
        };
        let whole = surface.area(0.0, 0.25);
        surface.add_steps(0.0, 0.25, whole, 1e-15 * whole, 40);
        to_limits(&mut surface.limits);
        surface
    }

    /// The area of a thin ring at this angle above the equator, times a
    /// constant that does not matter. Angles are parts of a full turn.
    fn ring(&self, angle: f64) -> f64 {
        let (sin, cos) = sin_cos_turn(angle);
        let [x, y] = self.circle(sin, cos);
        cos * elliptic::quarter(x, y)
    }

    /// On the circle at this height, the density goes from the first number,
    /// on the first axis, to the second one, on the second axis.
    fn circle(&self, height: f64, ring: f64) -> [f64; 2] {
        let [x, y, z] = self.ratios;
        let along = z * height * (z * height);
        [x, y].map(|r| (r * ring * (r * ring) + along).sqrt())
    }

    fn area(&self, from: f64, to: f64) -> f64 {
        let (middle, half) = ((from + to) / 2.0, (to - from) / 2.0);
        let part = |[x, weight]: [f64; 2]| {
            weight * (self.ring(middle - half * x) + self.ring(middle + half * x))
        };
        half * GAUSS.map(part).iter().sum::<f64>()
    }

    /// Cuts the angles in two until the integral is exact.
    fn add_steps(&mut self, from: f64, to: f64, area: f64, error: f64, cuts: u32) {
        let middle = (from + to) / 2.0;
        let halves = [self.area(from, middle), self.area(middle, to)];
        let sum = halves[0] + halves[1];
        if cuts == 0 || (sum - area).abs() <= error.max(4.0 * f64::EPSILON * sum) {
            self.steps.push(to);
            self.limits.push(sum);
        } else {
            self.add_steps(from, middle, halves[0], error, cuts - 1);
            self.add_steps(middle, to, halves[1], error, cuts - 1);
        }
    }

    /// Returns the point of the unit sphere that goes to a uniform point of
    /// the ellipsoid.
    fn point(&self, u: f64, v: f64) -> [f64; 3] {
        // The half below is the mirror of the half above.
        let side = 2.0 * u - 1.0;
        let (step, rest) = even::pick(&self.limits, side.abs());
        let (from, to) = (self.steps[step], self.steps[step + 1]);
        let whole = self.area(from, to);
        let angle = even::solve(from, to, from + rest * (to - from), |angle| {
            (self.area(from, angle) - rest * whole, self.ring(angle))
        });
        let (height, ring) = sin_cos_turn(angle);

        // The 4 quarters of the circle are mirrors of each other too.
        let quarter = (4.0 * v).floor();
        let rest = 4.0 * v - quarter;
        let back = quarter as u32 & 1 == 1;
        let share = if back { 1.0 - rest } else { rest };
        let [x, y] = self.circle(height, ring);
        let (sin, cos) = sin_cos_turn(elliptic::angle(x, y, share));
        let x = if (1.0..3.0).contains(&quarter) {
            -cos
        } else {
            cos
        };
        let y = if quarter >= 2.0 { -sin } else { sin };

        let mut point = [0.0; 3];
        let values = [ring * x, ring * y, height.copysign(side)];
        for (axis, value) in self.axes.into_iter().zip(values) {
            point[axis] = value;
        }
        point
    }
}
