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
/// cells and the other one is counted in them.
const CELL_SEED: u64 = 0x6365_6c6c;
const COUNT_SEED: u64 = 0x636f_756e;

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
pub struct Region<const D: usize> {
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
    /// The share of the points that must move to make the others right. It
    /// is a low estimate: an error smaller than a region is not in it.
    pub misplaced: f64,
    /// An error that moves a smaller share than this can be missed.
    pub smallest_seen: f64,
    /// The region with the most points too many.
    pub crowded: Region<D>,
    /// The region with the most points missing.
    pub empty: Region<D>,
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
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooFewPoints => write!(f, "the check needs at least {FEWEST_POINTS} points"),
            Self::NotFinite(point) => {
                write!(f, "point {point} must contain only finite numbers")
            }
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
    let right = sample((4 * points.len()).clamp(50_000, 4_000_000), COUNT_SEED);
    let tolerance = tolerance(&right);

    // Small regions see a local error. Large regions see a weak error that is
    // spread over the whole shape.
    let finest = (points.len() / 25).ilog2().clamp(2, 12);
    let cells = Cells::new(sample(100_000, CELL_SEED), finest, tolerance);
    let found = cells.count(points);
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
        .map(|measure| largest_gap(points, &right, tolerance, |p| measure.of(p)))
        .collect();

    let tests = (grids.len() + gaps.len()) as f64;
    let smallest = grids
        .iter()
        .map(|(above, _)| *above)
        .chain(gaps)
        .fold(1.0, f64::min);
    let p_value = (smallest * tests).min(1.0);
    let too_even = grids.iter().any(|(_, below)| below * tests < LIMIT);

    let verdict = if p_value < LIMIT {
        if repeated_share(points) > 0.2 {
            Verdict::Repeated
        } else {
            Verdict::NotUniform
        }
    } else if too_even {
        Verdict::TooEven
    } else {
        Verdict::Uniform
    };

    let level = finest.min(6);
    let (found, expected) = (merge(&found, level), merge(&expected, level));
    let (crowded, empty) = cells.extremes(level, &found, &expected);
    let noise = (1.0 / points.len() as f64 + 1.0 / right.len() as f64).sqrt();
    Ok(Report {
        verdict,
        p_value,
        misplaced: misplaced(&found, &expected, noise),
        smallest_seen: (3.0 * noise).min(1.0),
        crowded,
        empty,
    })
}

/// Differences smaller than this are rounding, not errors. Many samplers use
/// numbers with only 7 digits.
fn tolerance<const D: usize>(points: &[[f64; D]]) -> f64 {
    let largest = points
        .iter()
        .flatten()
        .fold(0.0f64, |max, v| max.max(v.abs()));
    1e-5 * crate::flat::extent(points) + 1e-6 * largest
}

/// A way to turn a point into one number: a distance from a place, or a
/// position along a direction.
///
/// When a point moves a little, these numbers move at most as much. So the
/// same tolerance is right for all of them. An angle would not have this.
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
/// Returns the chance to get a gap this large.
fn largest_gap<const D: usize>(
    points: &[[f64; D]],
    right: &[[f64; D]],
    tolerance: f64,
    measure: impl Fn(&[f64; D]) -> f64,
) -> f64 {
    let sorted = |points: &[[f64; D]]| {
        let mut values: Vec<f64> = points.iter().map(&measure).collect();
        values.sort_unstable_by(f64::total_cmp);
        values
    };
    let (a, b) = (sorted(points), sorted(right));
    // Values closer than the tolerance count as equal. Without this, a sphere
    // with a radius of 1.0000001 would be refused.
    let above = |a: &[f64], b: &[f64]| {
        let mut j = 0;
        let mut gap = 0.0f64;
        for (i, v) in a.iter().enumerate() {
            while j < b.len() && b[j] <= v + tolerance {
                j += 1;
            }
            gap = gap.max((i + 1) as f64 / a.len() as f64 - j as f64 / b.len() as f64);
        }
        gap
    };
    let gap = above(&a, &b).max(above(&b, &a));
    let n = 1.0 / (1.0 / a.len() as f64 + 1.0 / b.len() as f64);
    chance_of_gap(gap * n.sqrt())
}

/// Kolmogorov's law: the chance of a larger gap.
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
    fn new(mut points: Vec<[f64; D]>, depth: u32, tolerance: f64) -> Self {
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
            let middle = match cut(cell, tolerance) {
                Some((axis, place, middle)) => {
                    cuts[node] = (axis, place);
                    middle
                }
                // All the points are at one place: the second half is empty.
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
    fn extremes(&self, level: u32, found: &[usize], expected: &[usize]) -> (Region<D>, Region<D>) {
        let scale = total(expected) / total(found);
        let excess = |i: usize| found[i] as f64 * scale - expected[i] as f64;
        let region = |cell: usize| {
            let leaves = 1 << (self.depth - level);
            let inside = &self.points[self.starts[cell * leaves]..self.starts[(cell + 1) * leaves]];
            let n = inside.len().max(1) as f64;
            Region {
                place: std::array::from_fn(|i| inside.iter().map(|p| p[i] / n).sum()),
                times: found[cell] as f64 * scale / (expected[cell] as f64).max(1.0),
            }
        };
        let by_excess = |a: &usize, b: &usize| excess(*a).total_cmp(&excess(*b));
        (
            region((0..found.len()).max_by(by_excess).unwrap()),
            region((0..found.len()).min_by(by_excess).unwrap()),
        )
    }
}

/// Finds a cut near the middle of the points, and puts the points in order.
/// Returns the axis, the place, and the number of points before it.
fn cut<const D: usize>(points: &mut [[f64; D]], tolerance: f64) -> Option<(usize, f64, usize)> {
    let side = |axis: usize| {
        let values = || points.iter().map(|p| p[axis]);
        values().fold(f64::NEG_INFINITY, f64::max) - values().fold(f64::INFINITY, f64::min)
    };
    let sides: [f64; D] = std::array::from_fn(side);
    let mut axes: [usize; D] = std::array::from_fn(|i| i);
    axes.sort_by(|a, b| sides[*b].total_cmp(&sides[*a]));
    for axis in axes {
        let by_axis = |p: &[f64; D], q: &[f64; D]| p[axis].total_cmp(&q[axis]);
        let is_gap = |from: f64, to: f64| to - from > tolerance / 5.0;
        let place = |from: f64, to: f64| from / 2.0 + to / 2.0;
        let middle = points.len() / 2;
        if middle == 0 {
            return None;
        }
        // Most of the time, the cut in the middle is good.
        let (before, at, _) = points.select_nth_unstable_by(middle, by_axis);
        let to = at[axis];
        let from = before
            .iter()
            .map(|p| p[axis])
            .fold(f64::NEG_INFINITY, f64::max);
        if is_gap(from, to) {
            return Some((axis, place(from, to), middle));
        }
        // Many points can have the same value, such as the top of a box. A
        // cut there would split them by their rounding errors. So the cut
        // goes to the nearest place with a real gap.
        points.sort_unstable_by(by_axis);
        let found = (0..points.len())
            .flat_map(|step| [middle.wrapping_sub(step), middle + step])
            .find(|&i| {
                (1..points.len()).contains(&i) && is_gap(points[i - 1][axis], points[i][axis])
            });
        if let Some(i) = found {
            return Some((axis, place(points[i - 1][axis], points[i][axis]), i));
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
    for (&f, &e) in found.iter().zip(expected) {
        if f + e > 0 {
            cells += 1.0;
            sum += (f as f64 * ratio - e as f64 / ratio).powi(2) / (f + e) as f64;
        }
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
