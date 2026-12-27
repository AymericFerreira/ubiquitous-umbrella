//! Tells if points from any source are uniform in or on a shape.
//!
//! The points are compared with points of this library. So one test works for
//! all the shapes, and it needs no formula for each of them.

use std::fmt;

use rayon::prelude::*;

use crate::Shape;

/// A right sampler is refused about once in a million checks.
const LIMIT: f64 = 1e-6;

/// With fewer points, only very large errors could be seen.
pub const FEWEST_POINTS: usize = 100;

/// Seeds of the points of the library. Two sets are needed: one makes the
/// cells and the other one is counted in them. The numbers are strange on
/// purpose: points made with the same seed would look too even.
const CELL_SEED: u64 = 0x9d7c_31e5_a0b4_6f1b;
const COUNT_SEED: u64 = 0xc2a8_5f03_6be9_174d;

/// The part of a shape where the points should be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The inside of the shape.
    Interior,
    /// The boundary of the shape. In 2D, this is the outline.
    Surface,
}

/// The answer of [`check_points`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// No problem was found with this number of points.
    Uniform,
    /// The points cover the shape evenly, but more evenly than chance. This
    /// is normal for a grid or a spiral. It is not normal for random points.
    TooEven,
    /// Many points are at exactly the same place.
    Repeated,
    /// Some regions get too many points, and others too few.
    NotUniform,
}

/// A region with too many or too few points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Density<const D: usize> {
    /// The middle of the region.
    pub place: [f64; D],
    /// The number of points in the region, divided by the right number.
    pub times: f64,
}

/// What [`check_points`] found.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Report<const D: usize> {
    /// The answer.
    pub verdict: Verdict,
    /// The chance that a right sampler gives a difference this large. It
    /// already takes into account that many tests are done.
    pub p_value: f64,
    /// About the share of the points that are in the wrong place. An error
    /// with a pattern smaller than a region is not in it.
    pub misplaced: f64,
    /// An error over a large region can be missed when it moves a smaller
    /// share than this. A fine pattern can be missed even when it is larger.
    pub smallest_seen: f64,
    /// The region with the most points too many.
    pub crowded: Density<D>,
    /// The region with the most points missing.
    pub empty: Density<D>,
}

/// The reason why points could not be checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CheckError {
    /// There are fewer than [`FEWEST_POINTS`] points.
    TooFewPoints,
    /// A coordinate of this point is infinite or not a number. Points are
    /// counted from 0.
    NotFinite(usize),
    /// The rounding of the points is too large for the size of the shape.
    /// This happens with few digits, or far from zero with 32-bit numbers.
    TooFewDigits,
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooFewPoints => write!(f, "the check needs at least {FEWEST_POINTS} points"),
            Self::NotFinite(point) => {
                write!(f, "point {point} must contain only finite numbers")
            }
            Self::TooFewDigits => f.write_str(
                "the points have too few digits for the size of the shape: use more digits, \
                 or move the shape and the points to zero",
            ),
        }
    }
}

impl std::error::Error for CheckError {}

/// Checks that points are uniform in or on a shape.
///
/// The points can come from anywhere. They must be independent: use points
/// from one long run of the sampler, without sorting or choosing them.
///
/// The shape must be the one that the sampler promises, with the same sizes
/// and the same center. The same points and the same shape always give the
/// same report.
///
/// # Panics
///
/// Panics for the interior of a shape that has none, see
/// [`Shape::check_interior`].
pub fn check_points<const D: usize>(
    shape: &impl Shape<D>,
    part: Part,
    points: &[[f64; D]],
) -> Result<Report<D>, CheckError> {
    if points.len() < FEWEST_POINTS {
        return Err(CheckError::TooFewPoints);
    }
    if let Some(bad) = points.iter().position(|p| p.iter().any(|v| !v.is_finite())) {
        return Err(CheckError::NotFinite(bad));
    }
    let sample = |n, seed| match part {
        Part::Interior => shape.sample_interior(n, seed),
        Part::Surface => shape.sample_surface(n, seed),
    };
    let mut right = sample((4 * points.len()).clamp(50_000, 4_000_000), COUNT_SEED);
    let precision = Precision::of(points);
    let frame = Frame::new(&right, points, precision)?;
    let to_frame = |points: &mut [[f64; D]]| points.iter_mut().for_each(|p| *p = frame.to(p));
    let mut points = points.to_vec();
    let mut for_cells = sample(100_000, CELL_SEED);
    for list in [&mut points, &mut right, &mut for_cells] {
        to_frame(list);
    }

    // Small regions see a local error. Large regions see a weak error that is
    // spread over the whole shape.
    let finest = (points.len() / 25).ilog2().clamp(2, 12);
    let cells = Cells::new(for_cells, finest, &frame.rounding);
    let found = cells.count(&points);
    let expected = cells.count(&right);
    let mut levels = vec![finest, finest.min(6), finest.min(3)];
    levels.dedup();
    let grids: Vec<_> = levels
        .iter()
        .map(|&level| chi_square(&merge(&found, level), &merge(&expected, level)))
        .collect();

    let measures = measures(&right);
    let gaps: Vec<_> = measures
        .par_iter()
        .map(|measure| {
            let rounding = measure.rounding(&frame.rounding);
            largest_gap(&points, &right, rounding, |p| measure.of(p))
        })
        .collect();
    let noise = (1.0 / points.len() as f64 + 1.0 / right.len() as f64).sqrt();

    let tests = (grids.len() + gaps.len()) as f64;
    let smallest = grids
        .iter()
        .map(|(above, _)| *above)
        .chain(gaps.iter().map(|gap| chance_of_gap(gap / noise)))
        .fold(1.0, f64::min);
    let p_value = (smallest * tests).min(1.0);
    let too_even = grids.iter().any(|(_, below)| below * tests < LIMIT);

    // With all their digits, two random points are never the same. With few
    // digits, some are the same by chance.
    let refused = p_value < LIMIT;
    let copies = repeated_share(&points);
    let verdict = if copies > 0.2 && refused || copies > 0.01 && precision == Precision::Full {
        Verdict::Repeated
    } else if refused {
        Verdict::NotUniform
    } else if too_even {
        Verdict::TooEven
    } else {
        Verdict::Uniform
    };

    let level = finest.min(6);
    let (found, expected) = (merge(&found, level), merge(&expected, level));
    let (crowded, empty) = cells.extremes(level, &found, &expected);
    let back = |region: Density<D>| Density {
        place: frame.back(&region.place),
        ..region
    };
    // A gap is also a share of misplaced points.
    let gap = gaps
        .iter()
        .fold(0.0f64, |max, gap| max.max(gap - 2.0 * noise));
    Ok(Report {
        verdict,
        p_value,
        misplaced: misplaced(&found, &expected, noise).max(gap),
        smallest_seen: (3.0 * noise).min(1.0),
        crowded: back(crowded),
        empty: back(empty),
    })
}

/// How many digits the points have.
#[derive(Clone, Copy, PartialEq)]
enum Precision {
    Full,
    /// Each number is a 32-bit number.
    Single,
    /// Each number has this many digits after the first one, like in a text
    /// file.
    Digits(usize),
}

impl Precision {
    fn of<const D: usize>(points: &[[f64; D]]) -> Self {
        let step = points.len().div_ceil(1000);
        let some: Vec<f64> = points.iter().step_by(step).flatten().copied().collect();
        let has = |digits: &usize| {
            let same = |v: &f64| format!("{v:.digits$e}").parse() == Ok(*v);
            some.iter().all(same)
        };
        if let Some(digits) = (1..=11).find(has) {
            Self::Digits(digits)
        } else if some.iter().all(|v| f64::from(*v as f32) == *v) {
            Self::Single
        } else {
            Self::Full
        }
    }

    /// The largest rounding error of numbers up to `largest`.
    fn rounding(self, largest: f64) -> f64 {
        largest
            * match self {
                Self::Full => 1e-14,
                Self::Single => 4.0 * f64::from(f32::EPSILON),
                Self::Digits(digits) => 10f64.powi(-(digits as i32)),
            }
    }
}

/// Moves the shape to zero and gives all its sides a length of about 1.
///
/// Then a place far from zero does not matter, and a long side does not hide
/// a short one.
struct Frame<const D: usize> {
    middle: [f64; D],
    size: [f64; D],
    /// Smaller differences along each axis are rounding, not errors.
    rounding: [f64; D],
}

impl<const D: usize> Frame<D> {
    fn new(
        right: &[[f64; D]],
        points: &[[f64; D]],
        precision: Precision,
    ) -> Result<Self, CheckError> {
        let limits: [[f64; 2]; D] = std::array::from_fn(|axis| {
            let values = || right.iter().map(|p| p[axis]);
            let low = values().fold(f64::INFINITY, f64::min);
            let high = values().fold(f64::NEG_INFINITY, f64::max);
            [low, high]
        });
        let sides = limits.map(|[low, high]| high / 2.0 - low / 2.0);
        let longest = sides.iter().copied().fold(0.0, f64::max);
        let mut rounding = [0.0; D];
        let mut size = [longest; D];
        for axis in 0..D {
            let largest = points.iter().map(|p| p[axis].abs()).fold(0.0, f64::max);
            let largest = largest.min(limits[axis][0].abs().max(limits[axis][1].abs()));
            // A flat shape can have no size along an axis.
            if sides[axis] > 1e-9 * longest {
                // Sides that are almost equal get the same size. So a round
                // shape stays round.
                size[axis] = sides
                    .iter()
                    .copied()
                    .filter(|side| *side < 1.5 * sides[axis])
                    .fold(0.0, f64::max);
            }
            // Many samplers use numbers with only 7 digits inside.
            rounding[axis] = 1e-5 + precision.rounding(largest) / size[axis];
            if rounding[axis] > 0.02 {
                return Err(CheckError::TooFewDigits);
            }
        }
        Ok(Self {
            middle: limits.map(|[low, high]| low / 2.0 + high / 2.0),
            size,
            rounding,
        })
    }

    fn to(&self, p: &[f64; D]) -> [f64; D] {
        // Halves, because the difference of two huge numbers can overflow.
        std::array::from_fn(|i| 2.0 * ((p[i] / 2.0 - self.middle[i] / 2.0) / self.size[i]))
    }

    fn back(&self, p: &[f64; D]) -> [f64; D] {
        std::array::from_fn(|i| self.middle[i] + p[i] * self.size[i])
    }
}

/// A way to turn a point into one number: a distance from a place, or a
/// position along a direction.
///
/// When a point moves a little, these numbers also move only a little. An
/// angle would not have this: near the axis, it can change a lot.
enum Measure<const D: usize> {
    Along([f64; D]),
    /// The distance from the center, without one axis if there is a number.
    From([f64; D], Option<usize>),
}

impl<const D: usize> Measure<D> {
    #[inline]
    fn of(&self, p: &[f64; D]) -> f64 {
        match self {
            Self::Along(direction) => (0..D).map(|i| direction[i] * p[i]).sum(),
            Self::From(center, skipped) => (0..D)
                .filter(|i| Some(*i) != *skipped)
                .map(|i| p[i] - center[i])
                .fold(0.0, f64::hypot),
        }
    }

    /// The largest change of the number, when each axis has this rounding.
    fn rounding(&self, axes: &[f64; D]) -> f64 {
        match self {
            Self::Along(direction) => (0..D).map(|i| direction[i].abs() * axes[i]).sum(),
            Self::From(_, skipped) => (0..D)
                .filter(|i| Some(*i) != *skipped)
                .map(|i| axes[i])
                .fold(0.0, f64::hypot),
        }
    }
}

fn measures<const D: usize>(right: &[[f64; D]]) -> Vec<Measure<D>> {
    let mut all = Vec::new();
    // Directions along the axes and between them. Half of them would be the
    // opposite of the others, so the first number that is not 0 is positive.
    for code in 1..3usize.pow(D as u32) {
        let signs: [f64; D] =
            std::array::from_fn(|i| (code / 3usize.pow(i as u32) % 3) as f64 - 1.0);
        if signs.iter().find(|s| **s != 0.0) == Some(&1.0) {
            let length = signs.iter().map(|s| s * s).sum::<f64>().sqrt();
            all.push(Measure::Along(signs.map(|s| s / length)));
        }
    }
    let n = right.len() as f64;
    let center = std::array::from_fn(|i| right.iter().map(|p| p[i] / n).sum());
    all.push(Measure::From(center, None));
    if D > 2 {
        all.extend((0..D).map(|axis| Measure::From(center, Some(axis))));
    }
    all
}

/// Kolmogorov-Smirnov test between two sets of points, for one measure.
/// Returns the gap between their shares, from 0 to 1.
fn largest_gap<const D: usize>(
    points: &[[f64; D]],
    right: &[[f64; D]],
    rounding: f64,
    measure: impl Fn(&[f64; D]) -> f64,
) -> f64 {
    let sorted = |points: &[[f64; D]]| {
        let mut values: Vec<f64> = points.iter().map(&measure).collect();
        values.sort_unstable_by(f64::total_cmp);
        values
    };
    let (a, b) = (sorted(points), sorted(right));
    // Values closer than the rounding count as equal. Without this, a sphere
    // with a radius of 1.0000001 would be refused.
    let above = |a: &[f64], b: &[f64]| {
        let mut j = 0;
        let mut gap = 0.0f64;
        for (i, v) in a.iter().enumerate() {
            while j < b.len() && b[j] <= v + rounding {
                j += 1;
            }
            gap = gap.max((i + 1) as f64 / a.len() as f64 - j as f64 / b.len() as f64);
        }
        gap
    };
    above(&a, &b).max(above(&b, &a))
}

/// Kolmogorov's law: the chance of a larger gap. The gap is divided by its
/// noise.
fn chance_of_gap(gap: f64) -> f64 {
    if gap < 0.3 {
        return 1.0;
    }
    let sum: f64 = (1..=100)
        .map(|k| {
            let k = f64::from(k);
            let sign = if k % 2.0 == 1.0 { 1.0 } else { -1.0 };
            sign * (-2.0 * (k * gap).powi(2)).exp()
        })
        .sum();
    (2.0 * sum).clamp(0.0, 1.0)
}

/// Cuts space into cells that hold about the same number of right points.
///
/// The cells are the leaves of a tree. Each step cuts a cell in two halves,
/// across its longest side. Leaves with the same parent are neighbors, so
/// they can be merged into larger cells.
struct Cells<const D: usize> {
    depth: u32,
    /// The axis and the place of each cut. The halves of cut `i` are cut by
    /// `2 i + 1` and `2 i + 2`.
    cuts: Vec<(usize, f64)>,
    /// The points that made the cells, in the order of the cells.
    points: Vec<[f64; D]>,
    /// The first point of each leaf, then the end.
    starts: Vec<usize>,
}

impl<const D: usize> Cells<D> {
    fn new(mut points: Vec<[f64; D]>, depth: u32, rounding: &[f64; D]) -> Self {
        let mut cuts = vec![(0, f64::INFINITY); (1 << depth) - 1];
        let mut starts = vec![0; (1 << depth) + 1];
        starts[1 << depth] = points.len();
        let mut work = vec![(0, 0, points.len(), 0)];
        while let Some((node, from, to, level)) = work.pop() {
            if level == depth {
                starts[node + 1 - (1 << depth)] = from;
                continue;
            }
            let cell = &mut points[from..to];
            let middle = match cut(cell, rounding) {
                Some((axis, place, middle)) => {
                    cuts[node] = (axis, place);
                    middle
                }
                // No good place for a cut: the second half stays empty.
                None => cell.len(),
            };
            work.push((2 * node + 1, from, from + middle, level + 1));
            work.push((2 * node + 2, from + middle, to, level + 1));
        }
        Self {
            depth,
            cuts,
            points,
            starts,
        }
    }

    fn count(&self, points: &[[f64; D]]) -> Vec<usize> {
        let leaf = |p: &[f64; D]| {
            let mut node = 0;
            for _ in 0..self.depth {
                let (axis, place) = self.cuts[node];
                node = 2 * node + 1 + usize::from(p[axis] > place);
            }
            node + 1 - (1 << self.depth)
        };
        let mut counts = vec![0; 1 << self.depth];
        for p in points {
            counts[leaf(p)] += 1;
        }
        counts
    }

    /// Returns the cells with the most points too many and too few.
    fn extremes(
        &self,
        level: u32,
        found: &[usize],
        expected: &[usize],
    ) -> (Density<D>, Density<D>) {
        let scale = total(expected) / total(found);
        let excess = |i: usize| found[i] as f64 * scale - expected[i] as f64;
        let region = |cell: usize| {
            let leaves = 1 << (self.depth - level);
            let inside = &self.points[self.starts[cell * leaves]..self.starts[(cell + 1) * leaves]];
            let n = inside.len().max(1) as f64;
            Density {
                place: std::array::from_fn(|i| inside.iter().map(|p| p[i] / n).sum()),
                times: found[cell] as f64 * scale / (expected[cell] as f64).max(1.0),
            }
        };
        let by_excess = |a: &usize, b: &usize| excess(*a).total_cmp(&excess(*b));
        let used = || (0..found.len()).filter(|cell| expected[*cell] > 0);
        (
            region(used().max_by(by_excess).unwrap()),
            region(used().min_by(by_excess).unwrap()),
        )
    }
}

/// Finds a cut near the middle of the points, and puts the points in order.
/// Returns the axis, the place, and the number of points before it.
fn cut<const D: usize>(
    points: &mut [[f64; D]],
    rounding: &[f64; D],
) -> Option<(usize, f64, usize)> {
    let n = points.len();
    if n < 2 {
        return None;
    }
    let side = |axis: usize| {
        let values = || points.iter().map(|p| p[axis]);
        values().fold(f64::NEG_INFINITY, f64::max) - values().fold(f64::INFINITY, f64::min)
    };
    let sides: [f64; D] = std::array::from_fn(side);
    let mut axes: [usize; D] = std::array::from_fn(|i| i);
    axes.sort_by(|a, b| sides[*b].total_cmp(&sides[*a]));
    for axis in axes {
        let by_axis = |p: &[f64; D], q: &[f64; D]| p[axis].total_cmp(&q[axis]);
        let near = 2.0 * rounding[axis];
        // Many points can have the same value, such as the top of a box. A
        // cut there would split them by their rounding errors. So only few
        // points can be close to a cut.
        let is_good = |points: &[[f64; D]], place: f64| {
            let close = points.iter().filter(|p| (p[axis] - place).abs() < near);
            close.count() <= n / 100 + 1
        };
        // Most of the time, the cut in the middle is good.
        let (before, at, _) = points.select_nth_unstable_by(n / 2, by_axis);
        let from = before
            .iter()
            .map(|p| p[axis])
            .fold(f64::NEG_INFINITY, f64::max);
        let place = from / 2.0 + at[axis] / 2.0;
        if from < at[axis] && is_good(points, place) {
            return Some((axis, place, n / 2));
        }
        // Then go to the nearest gap that is large enough. Both halves must
        // keep a fair part of the points.
        points.sort_unstable_by(by_axis);
        let found = (0..n / 2 - n / 16)
            .flat_map(|step| [n / 2 - step, n / 2 + step])
            .find(|&i| i > 0 && points[i][axis] - points[i - 1][axis] > near);
        if let Some(i) = found {
            let place = points[i - 1][axis] / 2.0 + points[i][axis] / 2.0;
            return Some((axis, place, i));
        }
    }
    None
}

/// Adds the counts of neighbor cells, down to 2^level cells.
fn merge(counts: &[usize], level: u32) -> Vec<usize> {
    counts
        .chunks(counts.len() >> level)
        .map(|cells| cells.iter().sum())
        .collect()
}

fn total(counts: &[usize]) -> f64 {
    counts.iter().sum::<usize>() as f64
}

/// Chi-square test between two sets of counts. Returns the chance of a
/// larger difference, and the chance of a smaller one.
fn chi_square(found: &[usize], expected: &[usize]) -> (f64, f64) {
    let ratio = (total(expected) / total(found)).sqrt();
    let mut cells = 0.0;
    let mut sum = 0.0;
    let mut add = |f: usize, e: usize| {
        cells += 1.0;
        sum += (f as f64 * ratio - e as f64 / ratio).powi(2) / (f + e) as f64;
    };
    // The test is not exact for cells with very few points. So these cells
    // are put together.
    let is_small = |e: usize| (e as f64) < 5.0 * ratio * ratio;
    let mut small = (0, 0);
    for (&f, &e) in found.iter().zip(expected) {
        if is_small(e) {
            small = (small.0 + f, small.1 + e);
        } else {
            add(f, e);
        }
    }
    if small.0 + small.1 > 0 {
        add(small.0, small.1);
    }
    if cells < 2.0 {
        return (1.0, 1.0);
    }
    let below = gamma_share((cells - 1.0) / 2.0, sum / 2.0);
    (below.1, below.0)
}

/// The shares of the gamma law with shape `a` that are below and above `x`.
/// Both are computed without a loss of digits when they are small.
fn gamma_share(a: f64, x: f64) -> (f64, f64) {
    if x <= 0.0 {
        return (0.0, 1.0);
    }
    let front = (a * x.ln() - x - ln_gamma(a)).exp();
    if x < a + 1.0 {
        // A sum that converges fast for a small x.
        let (mut term, mut sum, mut k) = (1.0 / a, 1.0 / a, a);
        while term > sum * 1e-16 {
            k += 1.0;
            term *= x / k;
            sum += term;
        }
        let below = front * sum;
        (below, 1.0 - below)
    } else {
        // A continued fraction (Lentz's method) for a large x.
        let tiny = 1e-300;
        let mut b = x + 1.0 - a;
        let (mut c, mut d) = (1.0 / tiny, 1.0 / b);
        let mut h = d;
        for i in 1..100_000 {
            let i = f64::from(i);
            let an = -i * (i - a);
            b += 2.0;
            d = an * d + b;
            d = 1.0 / if d.abs() < tiny { tiny } else { d };
            c = b + an / c;
            c = if c.abs() < tiny { tiny } else { c };
            h *= d * c;
            if (d * c - 1.0).abs() < 1e-15 {
                break;
            }
        }
        let above = front * h;
        (1.0 - above, above)
    }
}

/// Stirling's formula. Small values first move up, where it is exact enough.
fn ln_gamma(mut x: f64) -> f64 {
    let mut shift = 0.0;
    while x < 10.0 {
        shift -= x.ln();
        x += 1.0;
    }
    let y = 1.0 / (x * x);
    let series = (1.0 / 12.0 - y * (1.0 / 360.0 - y * (1.0 / 1260.0 - y / 1680.0))) / x;
    shift + (x - 0.5) * x.ln() - x + (2.0 * std::f64::consts::PI).ln() / 2.0 + series
}

/// The share of the points that are in the wrong cell, without the part that
/// chance alone explains.
fn misplaced(found: &[usize], expected: &[usize], noise: f64) -> f64 {
    let (n, m) = (total(found), total(expected));
    let mut difference = 0.0;
    let mut by_chance = 0.0;
    for (&f, &e) in found.iter().zip(expected) {
        difference += (f as f64 / n - e as f64 / m).abs() / 2.0;
        // The mean size of a normal number is sqrt(2 / π).
        by_chance += (e as f64 / m * std::f64::consts::FRAC_2_PI).sqrt() * noise / 2.0;
    }
    (difference * difference - by_chance * by_chance)
        .max(0.0)
        .sqrt()
}

/// The share of the points that have the same place as another point.
fn repeated_share<const D: usize>(points: &[[f64; D]]) -> f64 {
    let mut sorted = points.to_vec();
    let compare = |p: &[f64; D], q: &[f64; D]| {
        let pairs = p.iter().zip(q);
        pairs.fold(std::cmp::Ordering::Equal, |order, (a, b)| {
            order.then(a.total_cmp(b))
        })
    };
    sorted.sort_unstable_by(compare);
    let same = sorted.windows(2).filter(|pair| pair[0] == pair[1]).count();
    same as f64 / points.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gamma_shares_match_known_values() {
        // Values of scipy.stats.chi2.sf.
        for (freedom, value, above) in [
            (7.0, 14.067_140_449_340_169, 0.05),
            (63.0, 131.375_6, 9.983_86e-7),
            (1.0, 0.001, 0.974_773),
            (4095.0, 4095.0, 0.497_061),
        ] {
            let (_, found) = gamma_share(freedom / 2.0, value / 2.0);
            assert!((found / above - 1.0).abs() < 1e-5, "{freedom}: {found}");
        }
    }

    #[test]
    fn gaps_match_known_values() {
        // The usual limits of the Kolmogorov-Smirnov test.
        assert!((chance_of_gap(1.358_1) - 0.05).abs() < 1e-4);
        assert!((chance_of_gap(1.949_5) - 0.001).abs() < 1e-5);
    }
}
