//! Points that are spread more evenly than random points.
//!
//! Random points make groups and gaps by chance. Even points avoid both, so
//! the mean of a smooth function over them is much closer to the exact one.
//!
//! They start as Sobol points in the unit cube: each box of a regular grid
//! gets the same number of them, for many grids at once. Owen's scrambling
//! then moves them at random, in a way that keeps this. So each point alone is
//! still exactly uniform, and another seed gives other points.
//!
//! Then each shape bends the cube into itself. Any formula that gives uniform
//! points is right for random numbers. But here it must also keep neighbours
//! together: a mirror or a second try would break the even spread.

use rayon::prelude::*;

use crate::{
    flat::{mix, to_limits},
    shape::BLOCK,
    Region, Uniform,
};

/// Streams of a seed that only the scrambling uses.
const INTERIOR: u64 = 1 << 62;
const SURFACE: u64 = INTERIOR | 1 << 63;

/// Sobol numbers have this many bits. An `f64` keeps 53 of them.
const BITS: u32 = 54;
/// The scrambling works on this many bits at once.
const GROUP: u32 = 6;
const GROUPS: usize = (BITS / GROUP) as usize;

/// Which part of a shape the points are for. Without it, the same seed would
/// give related points inside and on the surface.
#[derive(Clone, Copy)]
pub(crate) enum Part {
    Interior,
    Surface,
}

/// Fills `out` with even points. `point` turns a uniform point of the unit
/// cube into a uniform point of the shape. If the shape needs fewer than 3
/// numbers, it must use the first ones.
pub(crate) fn fill<const D: usize>(
    out: &mut [[f64; D]],
    seed: u64,
    part: Part,
    point: impl Fn([f64; 3]) -> [f64; D] + Sync,
) {
    let cube = Cube::new(seed, part);
    let fill_block = |(index, block): (usize, &mut [[f64; D]])| {
        let first = (index * BLOCK) as u64;
        for (p, unit) in block.iter_mut().zip(cube.points(first)) {
            *p = point(unit);
        }
    };
    if out.len() <= BLOCK {
        fill_block((0, out));
    } else {
        out.par_chunks_mut(BLOCK).enumerate().for_each(fill_block);
    }
}

/// Like [`fill`], but `point` can refuse a point. Then the next one takes its
/// place.
pub(crate) fn fill_some<const D: usize>(
    out: &mut [[f64; D]],
    seed: u64,
    part: Part,
    point: impl Fn([f64; 3]) -> Option<[f64; D]> + Sync,
) {
    let cube = Cube::new(seed, part);
    let block = |index: usize| -> Vec<[f64; D]> {
        let first = (index * BLOCK) as u64;
        let candidates = cube.points(first).take(BLOCK);
        candidates.filter_map(&point).collect()
    };
    let mut done = 0;
    let mut index = 0;
    while done < out.len() {
        // The blocks stay in order, so the number of threads never changes
        // the result.
        let together = (out.len() - done).div_ceil(BLOCK).min(64);
        let blocks: Vec<_> = if together == 1 {
            vec![block(index)]
        } else {
            let range = index..index + together;
            range.into_par_iter().map(block).collect()
        };
        for points in blocks {
            let count = points.len().min(out.len() - done);
            out[done..done + count].copy_from_slice(&points[..count]);
            done += count;
        }
        index += together;
    }
}

/// Fills `out` with even points in the box around a shape, and keeps those
/// inside the shape. When too few are inside, it gives random points.
pub(crate) fn fill_in_box<const D: usize>(shape: &impl Region<D>, out: &mut [[f64; D]], seed: u64) {
    const TRIALS: usize = 4096;
    const FEWEST: usize = TRIALS / 64;
    let [low, high] = shape.bounds();
    let place = |unit: [f64; 3]| {
        // Half of each number, because the size of a huge box can overflow.
        let p = std::array::from_fn(|i| {
            2.0 * (low[i] / 2.0 + unit[i] * (high[i] / 2.0 - low[i] / 2.0))
        });
        shape.contains(p).then_some(p)
    };
    let cube = Cube::new(seed, Part::Interior);
    if cube.points(0).take(TRIALS).filter_map(place).count() < FEWEST {
        shape.fill_interior(out, seed);
    } else {
        fill_some(out, seed, Part::Interior, place);
    }
}

/// Scrambled Sobol points in the unit cube.
struct Cube {
    directions: [[u64; BITS as usize]; 3],
    keys: [[u64; GROUPS]; 3],
}

impl Cube {
    fn new(seed: u64, part: Part) -> Self {
        let stream = match part {
            Part::Interior => INTERIOR,
            Part::Surface => SURFACE,
        };
        let mut random = Uniform::new(seed, stream);
        Self {
            directions: directions(),
            keys: std::array::from_fn(|_| std::array::from_fn(|_| random.bits())),
        }
    }

    /// Returns the points from number `first` on.
    fn points(&self, first: u64) -> impl Iterator<Item = [f64; 3]> + '_ {
        // In this order, two points in a row differ by one direction.
        let order = first ^ (first >> 1);
        let mut point = self.directions.map(|directions| {
            let used = (0..BITS as usize).filter(|bit| order >> bit & 1 == 1);
            used.fold(0, |sum, bit| sum ^ directions[bit])
        });
        (first..).map(move |number| {
            let axis = |i: usize| scramble(point[i], &self.keys[i]);
            let unit = [axis(0), axis(1), axis(2)];
            let bit = (number + 1).trailing_zeros() as usize;
            for (value, directions) in point.iter_mut().zip(&self.directions) {
                *value ^= directions[bit];
            }
            unit
        })
    }
}

/// The directions of the first 3 Sobol axes, from the table of Joe and Kuo.
fn directions() -> [[u64; BITS as usize]; 3] {
    let mut numbers = [[1u64; BITS as usize]; 3];
    numbers[2][1] = 3;
    for i in 1..BITS as usize {
        numbers[1][i] = (2 * numbers[1][i - 1]) ^ numbers[1][i - 1];
    }
    for i in 2..BITS as usize {
        numbers[2][i] = (2 * numbers[2][i - 1]) ^ (4 * numbers[2][i - 2]) ^ numbers[2][i - 2];
    }
    numbers.map(|axis| std::array::from_fn(|i| axis[i] << (63 - i)))
}

/// Owen's scrambling: each bit is flipped or not, by a coin that depends on
/// all the bits before it. Returns a number from 0 (included) to 1 (excluded).
#[inline]
fn scramble(value: u64, keys: &[u64; GROUPS]) -> f64 {
    let mut flips = 0;
    for (group, key) in keys.iter().enumerate() {
        let shift = 64 - GROUP * (group as u32 + 1);
        // The bits before this group choose 64 coins. The first bit of the
        // group uses coin 1, the second one coin 2 or 3, and so on.
        let before = if group == 0 {
            0
        } else {
            value >> (shift + GROUP)
        };
        let coins = hash(key ^ before.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let bits = value >> shift & 63;
        for level in (0..GROUP).rev() {
            let coin = 1 << (GROUP - 1 - level) | bits >> (level + 1);
            flips |= (coins >> coin & 1) << (shift + level);
        }
    }
    const SCALE: f64 = 1.0 / (1u64 << 53) as f64;
    ((value ^ flips) >> 11) as f64 * SCALE
}

/// The last step of the SplitMix64 generator.
#[inline]
fn hash(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Picks a part, and makes a new uniform number from what is left of `unit`.
///
/// So a pick costs no extra axis. Parts that are close in the list must also
/// be close in space, to keep the points even.
#[inline]
pub(crate) fn pick(limits: &[f64], unit: f64) -> (usize, f64) {
    let part = limits
        .partition_point(|limit| *limit <= unit)
        .min(limits.len() - 1);
    let start = if part == 0 { 0.0 } else { limits[part - 1] };
    let rest = (unit - start) / (limits[part] - start);
    (part, rest.clamp(0.0, 1.0))
}

/// Returns a uniform point in a triangle. No fold: a square root goes from
/// the first corner to the opposite side.
#[inline]
pub(crate) fn triangle_point<const D: usize>(
    [a, b, c]: [[f64; D]; 3],
    [u, v]: [f64; 2],
) -> [f64; D] {
    let away = u.sqrt();
    mix(a, [b, c], [away * (1.0 - v), away * v])
}

/// Returns a uniform point in a tetrahedron, in the same way.
#[inline]
pub(crate) fn tetrahedron_point([a, b, c, d]: [[f64; 3]; 4], [u, v, w]: [f64; 3]) -> [f64; 3] {
    let away = crate::math::cube_root(u);
    let across = away * v.sqrt();
    mix(
        a,
        [b, c, d],
        [away - across, across * (1.0 - w), across * w],
    )
}

/// Returns the height in a half ball of radius 1 below which there is this
/// share of its volume. The height starts at 0, at the flat side.
#[inline]
pub(crate) fn half_ball_height(share: f64) -> f64 {
    // With d the distance to the top, the volume above is d² (3 - d) / 2 of
    // the half ball. The square root of this has no flat part, so Newton's
    // steps are fast everywhere.
    let goal = (2.0 * (1.0 - share)).sqrt();
    let mut d = goal / 3f64.sqrt();
    for _ in 0..4 {
        let root = (3.0 - d).sqrt();
        d -= (d * root - goal) / (root - d / (2.0 * root));
    }
    1.0 - d
}

/// Finds x between `low` and `high` where a growing function is 0. `function`
/// returns its value and its slope.
#[inline]
pub(crate) fn solve(
    mut low: f64,
    mut high: f64,
    mut x: f64,
    function: impl Fn(f64) -> (f64, f64),
) -> f64 {
    for _ in 0..100 {
        let (value, slope) = function(x);
        if value > 0.0 {
            high = x;
        } else {
            low = x;
        }
        // Newton's step is fast. Cutting in two is safe.
        let next = x - value / slope;
        if (next - x).abs() <= 4.0 * f64::EPSILON * x.abs() {
            return next.clamp(low, high);
        }
        x = if next > low && next < high {
            next
        } else {
            (low + high) / 2.0
        };
        if high - low <= f64::EPSILON * high.abs() {
            break;
        }
    }
    x
}

/// Puts parts in an order where neighbours in the list are neighbours in
/// space. Returns their numbers, and the limits for [`pick`].
///
/// The order follows a Hilbert curve: a line that visits all the cells of a
/// grid, always going to a cell that touches the last one.
pub(crate) fn along_curve(centers: &[[f64; 3]], limits: &[f64]) -> (Vec<usize>, Vec<f64>) {
    let axis = |i: usize| centers.iter().map(move |c| c[i]);
    let low = [0, 1, 2].map(|i| axis(i).fold(f64::INFINITY, f64::min));
    let high = [0, 1, 2].map(|i| axis(i).fold(f64::NEG_INFINITY, f64::max));
    // Half of each number, because the distance between two huge ones can
    // overflow.
    let size = [0, 1, 2]
        .map(|i| high[i] / 2.0 - low[i] / 2.0)
        .iter()
        .fold(f64::MIN_POSITIVE, |max, v| v.max(max));
    let cells = ((1u32 << HILBERT_BITS) - 1) as f64;
    let mut order: Vec<_> = centers
        .iter()
        .enumerate()
        .map(|(number, center)| {
            let place = [0, 1, 2].map(|i| (center[i] / 2.0 - low[i] / 2.0) / size * cells);
            (hilbert(place.map(|p| p as u32)), number)
        })
        .collect();
    order.sort_unstable();
    let order: Vec<_> = order.iter().map(|(_, number)| *number).collect();
    let share = |i: usize| limits[i] - if i == 0 { 0.0 } else { limits[i - 1] };
    let mut limits: Vec<_> = order.iter().map(|i| share(*i)).collect();
    to_limits(&mut limits);
    (order, limits)
}

const HILBERT_BITS: u32 = 16;

/// Returns the place of a cell on the Hilbert curve, by Skilling's method.
fn hilbert(mut cell: [u32; 3]) -> u64 {
    let mut bit = 1 << (HILBERT_BITS - 1);
    while bit > 1 {
        let below = bit - 1;
        for i in 0..3 {
            if cell[i] & bit != 0 {
                cell[0] ^= below;
            } else {
                let swap = (cell[0] ^ cell[i]) & below;
                cell[0] ^= swap;
                cell[i] ^= swap;
            }
        }
        bit >>= 1;
    }
    cell[1] ^= cell[0];
    cell[2] ^= cell[1];
    let mut flip = 0;
    let mut bit = 1 << (HILBERT_BITS - 1);
    while bit > 1 {
        if cell[2] & bit != 0 {
            flip ^= bit - 1;
        }
        bit >>= 1;
    }
    let cell = cell.map(|v| v ^ flip);
    (0..HILBERT_BITS).rev().fold(0, |place, bit| {
        cell.iter()
            .fold(place, |place, v| place << 1 | u64::from(v >> bit & 1))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(seed: u64, n: usize) -> Vec<[f64; 3]> {
        Cube::new(seed, Part::Interior).points(0).take(n).collect()
    }

    /// Counts the points in each box of a grid with these numbers of cells.
    fn counts(points: &[[f64; 3]], sides: [usize; 3]) -> Vec<usize> {
        let mut counts = vec![0; sides.iter().product()];
        for p in points {
            let [x, y, z] = [0, 1, 2].map(|i| (p[i] * sides[i] as f64) as usize);
            counts[(x * sides[1] + y) * sides[2] + z] += 1;
        }
        counts
    }

    #[test]
    fn each_box_of_each_grid_gets_the_same_number() {
        for seed in 0..4 {
            let points = points(seed, 1 << 12);
            // The first two axes are perfect: one point in each box.
            for x in 0..=12 {
                let sides = [1 << x, 1 << (12 - x), 1];
                assert!(counts(&points, sides).iter().all(|c| *c == 1), "{sides:?}");
            }
            // Three axes need boxes that are two times larger.
            for x in 0..=11 {
                for y in 0..=11 - x {
                    let sides = [1 << x, 1 << y, 1 << (11 - x - y)];
                    assert!(counts(&points, sides).iter().all(|c| *c == 2), "{sides:?}");
                }
            }
        }
    }

    /// One point from each of many seeds: they must look like random points.
    #[test]
    fn one_point_alone_is_uniform() {
        const SEEDS: u64 = 40_000;
        for number in [0, 1, 1000] {
            let points: Vec<_> = (0..SEEDS)
                .map(|seed| {
                    let cube = Cube::new(seed, Part::Surface);
                    let point = cube.points(number).next();
                    point.unwrap()
                })
                .collect();
            let counts = counts(&points, [8, 8, 8]);
            let expected = SEEDS as f64 / 512.0;
            let square = |c: &usize| (*c as f64 - expected).powi(2) / expected;
            let chi2: f64 = counts.iter().map(square).sum();
            assert!((chi2 - 511.0) / (2.0f64 * 511.0).sqrt() < 4.0, "{chi2}");
        }
    }

    #[test]
    fn any_start_gives_the_same_points() {
        let cube = Cube::new(3, Part::Interior);
        let all: Vec<_> = cube.points(0).take(5000).collect();
        for first in [1usize, 2, 7, 1024, 4095] {
            assert_eq!(cube.points(first as u64).next(), Some(all[first]));
        }
    }

    #[test]
    fn the_curve_goes_to_a_neighbour() {
        // The first cells of the grid, in the order of the curve.
        let mut cells: Vec<_> = (0..512u32)
            .map(|i| [i >> 6, i >> 3 & 7, i & 7])
            .map(|cell| (hilbert(cell), cell))
            .collect();
        cells.sort_unstable();
        for pair in cells.windows(2) {
            let distance: u32 = (0..3).map(|i| pair[0].1[i].abs_diff(pair[1].1[i])).sum();
            assert_eq!(distance, 1);
        }
    }

    #[test]
    fn half_ball_heights_are_right() {
        for i in 0..=1000 {
            let share = f64::from(i) / 1000.0;
            let h = half_ball_height(share);
            assert!((h * (3.0 - h * h) / 2.0 - share).abs() < 1e-15, "{share}");
        }
    }
}
