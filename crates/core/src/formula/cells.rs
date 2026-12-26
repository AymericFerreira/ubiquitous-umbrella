//! Cuts a box into cells, and picks points in the cells that can hold some.

use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap},
};

use super::{
    bounds::{Judge, Pass},
    error::FormulaError,
    interval::{larger, smaller, Interval},
    steps::{Key, Steps},
};
use crate::{flat::to_limits, Uniform};

/// The lowest and the highest corner of a cell.
pub(super) type Cell<const D: usize> = [[f64; D]; 2];

/// Cells are not cut into parts that are smaller than this share of the box.
const SMALLEST: f64 = 1.0 / (1u64 << 42) as f64;

/// All the short forms of a formula together have at most this many steps.
const MOST_KEPT_STEPS: usize = 4_000_000;

/// The formula, and its short forms. In a cell where one side of a minimum
/// always wins, the other side is not needed.
pub(super) struct Forms {
    pub all: Vec<Steps>,
    numbers: HashMap<Key, u32>,
    kept: usize,
}

impl Forms {
    pub fn new(steps: Steps) -> Self {
        Self {
            all: vec![steps],
            numbers: HashMap::new(),
            kept: 0,
        }
    }

    pub fn add(&mut self, steps: Steps) -> u32 {
        *self.numbers.entry(steps.key()).or_insert_with(|| {
            self.kept += steps.places();
            self.all.push(steps);
            self.all.len() as u32 - 1
        })
    }

    /// Returns the form for the box of the last run.
    pub fn shorten<const D: usize>(&mut self, form: u32, pass: &Pass<D>) -> u32 {
        let steps = &self.all[form as usize];
        let is_decided = |i: usize| steps.ops[i].has_sides() && pass.winner(steps, i).is_some();
        if self.kept > MOST_KEPT_STEPS || !(0..steps.ops.len()).any(is_decided) {
            return form;
        }
        let short = steps.choose(|i| pass.winner(steps, i));
        self.add(short)
    }
}

/// Cuts a cell in the middle. Returns nothing when the cell is too small.
pub(super) fn cut<const D: usize>(
    [low, high]: &Cell<D>,
    axis: usize,
    whole: &Cell<D>,
) -> Option<[Cell<D>; 2]> {
    let width = high[axis] - low[axis];
    let middle = low[axis] + width / 2.0;
    let is_large = width > SMALLEST * (whole[1][axis] - whole[0][axis]);
    if !(is_large && low[axis] < middle && middle < high[axis]) {
        return None;
    }
    let (mut end, mut start) = (*high, *low);
    end[axis] = middle;
    start[axis] = middle;
    Some([[*low, end], [start, *high]])
}

/// Cuts a cell along the axis where the formula changes the most. When a slope
/// has no bound, it cuts the longest side.
pub(super) fn cut_best<const D: usize>(
    cell: &Cell<D>,
    slopes: Option<[Interval; D]>,
    whole: &Cell<D>,
) -> Option<[Cell<D>; 2]> {
    let slopes = slopes.filter(|slopes| slopes.iter().all(|slope| slope.is_finite()));
    let change = |axis: usize| {
        let width = cell[1][axis] - cell[0][axis];
        (
            slopes.map_or(1.0, |slopes| slopes[axis].most()) * width,
            width,
        )
    };
    (0..D)
        .filter_map(|axis| Some((change(axis), cut(cell, axis, whole)?)))
        .reduce(|best, other| {
            let ((a, a_width), (b, b_width)) = (best.0, other.0);
            if b > a || (b == a && b_width > a_width) {
                other
            } else {
                best
            }
        })
        .map(|(_, parts)| parts)
}

/// Something that waits to be cut. The largest key is the first.
pub(super) struct Waiting<T> {
    pub key: f64,
    /// Without it, equal keys could come in any order.
    pub number: usize,
    pub item: T,
}

impl<T> Ord for Waiting<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        let by_key = self.key.total_cmp(&other.key);
        by_key.then(other.number.cmp(&self.number))
    }
}

impl<T> PartialOrd for Waiting<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> PartialEq for Waiting<T> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl<T> Eq for Waiting<T> {}

/// Picks a part by its size. It gives the same part as [`crate::flat::pick`],
/// but a table tells where to start, and this is faster for many parts.
#[derive(Debug)]
pub(super) struct Picker {
    limits: Vec<f64>,
    /// The first part to look at, for equal steps of the random number.
    starts: Vec<u32>,
}

impl Picker {
    pub fn new(mut sizes: Vec<f64>) -> Self {
        to_limits(&mut sizes);
        // With a power of two, the place in the table is exact.
        let count = sizes.len().next_power_of_two();
        let mut part = 0;
        let starts = (0..count)
            .map(|i| {
                while sizes[part] <= i as f64 / count as f64 {
                    part += 1;
                }
                part as u32
            })
            .collect();
        Self {
            limits: sizes,
            starts,
        }
    }

    #[inline]
    pub fn pick(&self, random: &mut Uniform) -> usize {
        let pick = random.unit();
        let start = self.starts[(pick * self.starts.len() as f64) as usize] as usize;
        // The last limit is 1, so a part is found.
        let more = self.limits[start..].iter().position(|limit| *limit > pick);
        start + more.unwrap_or(0)
    }
}

/// Returns a uniform place from `low` to `high`, and never outside.
#[inline]
pub(super) fn place(low: f64, high: f64, random: &mut Uniform) -> f64 {
    smaller(random.range(low, high), high)
}

/// How far a cover is refined.
#[derive(Clone, Copy)]
pub(super) struct Effort {
    /// The size of the cells that need a test, as a share of the size that is
    /// proven inside.
    pub tested: f64,
    pub cells: usize,
    /// The most steps of the formula in total.
    pub work: usize,
}

/// Cells that hold all the points of a box where the formula is negative.
///
/// The box can be flat along some axes. Then its size is an area or a length.
#[derive(Debug)]
pub(super) struct Cover<const D: usize> {
    cells: Vec<Covered<D>>,
    picker: Picker,
    /// The size of all the cells.
    pub size: f64,
    /// The size of the points inside is proven to be between these two.
    pub size_bounds: [f64; 2],
}

#[derive(Debug, Clone, Copy)]
struct Covered<const D: usize> {
    cell: Cell<D>,
    form: u32,
}

/// The form of cells that are proven inside.
const NO_TEST: u32 = u32::MAX;

struct Mixed<const D: usize> {
    covered: Covered<D>,
    size: f64,
    slopes: Option<[Interval; D]>,
    problem: Option<FormulaError>,
}

impl<const D: usize> Cover<D> {
    /// Returns nothing when it is proven that no point is inside.
    pub fn new(
        whole: &Cell<D>,
        forms: &mut Forms,
        judge: &mut Judge<D>,
        effort: Effort,
    ) -> Result<Option<Self>, FormulaError> {
        let is_flat = std::array::from_fn(|axis| whole[0][axis] == whole[1][axis]);
        let mut done: Vec<Covered<D>> = Vec::new();
        let mut waiting = BinaryHeap::new();
        let (mut inside, mut tested, mut counted) = (0.0, 0.0, f64::INFINITY);
        let mut problems = 0;
        let mut number = 0;
        let last_work = judge.work + effort.work;
        let mut parts = vec![(*whole, 0)];
        loop {
            for (cell, form) in parts.drain(..) {
                let size = size(&cell, &is_flat, |a, b| a - b, |a, b| a * b);
                let (form, slopes, problem) = match judge.run(&forms.all[form as usize], &cell) {
                    Ok(bounds) if bounds.value.low >= 0.0 => continue,
                    Ok(bounds) if bounds.value.high < 0.0 => {
                        inside += size;
                        done.push(Covered {
                            cell,
                            form: NO_TEST,
                        });
                        continue;
                    }
                    Ok(bounds) => (forms.shorten(form, &judge.pass), Some(bounds.slopes), None),
                    Err(problem) => (form, None, Some(problem)),
                };
                tested += size;
                problems += usize::from(problem.is_some());
                number += 1;
                waiting.push(Waiting {
                    // Cells with a problem must go away, so they are first.
                    key: if problem.is_some() { 1e6 * size } else { size },
                    number,
                    item: Mixed {
                        covered: Covered { cell, form },
                        size,
                        slopes,
                        problem,
                    },
                });
            }
            // After many subtractions, a small sum is only rounding errors.
            if tested < counted / 1000.0 {
                tested = waiting
                    .iter()
                    .map(|w: &Waiting<Mixed<D>>| w.item.size)
                    .sum();
                counted = tested;
            }
            let is_good = problems == 0 && tested <= effort.tested * inside;
            if is_good || done.len() + waiting.len() >= effort.cells || judge.work >= last_work {
                break;
            }
            let Some(Waiting { item, .. }) = waiting.pop() else {
                break;
            };
            let Some(halves) = cut_best(&item.covered.cell, item.slopes, whole) else {
                // This cell is as small as a cell can be.
                match item.problem {
                    Some(problem) => return Err(problem),
                    None => done.push(item.covered),
                }
                continue;
            };
            tested -= item.size;
            problems -= usize::from(item.problem.is_some());
            parts.extend(halves.map(|cell| (cell, item.covered.form)));
        }
        for Waiting { item, .. } in waiting.into_sorted_vec() {
            match item.problem {
                Some(problem) => return Err(problem),
                None => done.push(item.covered),
            }
        }
        if done.is_empty() {
            return Ok(None);
        }
        let sizes: Vec<f64> = done
            .iter()
            .map(|c| size(&c.cell, &is_flat, |a, b| a - b, |a, b| a * b))
            .collect();
        let total = sizes.iter().sum();
        Ok(Some(Self {
            size_bounds: size_bounds(&done, &is_flat),
            cells: done,
            picker: Picker::new(sizes),
            size: total,
        }))
    }

    /// Makes a uniform point in the cells, and keeps it if it is inside.
    #[inline]
    pub fn candidate(&self, forms: &[Steps], random: &mut Uniform) -> Option<[f64; D]> {
        let Covered {
            cell: [low, high],
            form,
        } = &self.cells[self.picker.pick(random)];
        let p = std::array::from_fn(|i| {
            if low[i] == high[i] {
                low[i]
            } else {
                place(low[i], high[i], random)
            }
        });
        (*form == NO_TEST || forms[*form as usize].value(p) < 0.0).then_some(p)
    }

    /// The smallest box around the cells.
    pub fn around(&self) -> Cell<D> {
        let mut around = self.cells[0].cell;
        for covered in &self.cells {
            for axis in 0..D {
                around[0][axis] = smaller(around[0][axis], covered.cell[0][axis]);
                around[1][axis] = larger(around[1][axis], covered.cell[1][axis]);
            }
        }
        around
    }

    #[cfg(test)]
    pub fn cells(&self) -> impl Iterator<Item = (Cell<D>, bool)> + '_ {
        self.cells.iter().map(|c| (c.cell, c.form == NO_TEST))
    }
}

/// The product of the widths of a cell. Flat axes do not count.
pub(super) fn size<const D: usize>(
    [low, high]: &Cell<D>,
    is_flat: &[bool; D],
    minus: impl Fn(f64, f64) -> f64,
    times: impl Fn(f64, f64) -> f64,
) -> f64 {
    (0..D)
        .filter(|axis| !is_flat[*axis])
        .fold(1.0, |size, axis| times(size, minus(high[axis], low[axis])))
}

/// The size of the cells that are proven inside, and the size of all the
/// cells. The first one is rounded down, and the second one is rounded up.
fn size_bounds<const D: usize>(cells: &[Covered<D>], is_flat: &[bool; D]) -> [f64; 2] {
    let point = Interval::point;
    let mut sums = [Interval::ZERO; 2];
    for Covered { cell, form } in cells {
        let mut size = point(1.0);
        for axis in (0..D).filter(|axis| !is_flat[*axis]) {
            size = size.mul(point(cell[1][axis]).sub(point(cell[0][axis])));
        }
        if *form == NO_TEST {
            sums[0] = sums[0].add(size);
        }
        sums[1] = sums[1].add(size);
    }
    [sums[0].low, sums[1].high]
}
