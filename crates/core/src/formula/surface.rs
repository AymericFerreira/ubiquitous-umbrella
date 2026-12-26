//! Cuts the surface into patches that are easy to fill.
//!
//! Take a cell where the slope along one axis is never 0. Then the formula
//! only goes up or only goes down along this axis. So each line along the axis
//! crosses the surface at most once. The surface in this cell is a height above
//! a flat face of the cell, and no part of it can be missed.
//!
//! Where a minimum, a maximum or an absolute value has no clear winner, the
//! cell gets one patch for each side that can win. A patch then keeps only the
//! points where its own side wins.

use std::{
    collections::{BinaryHeap, HashMap},
    rc::Rc,
};

use super::{
    bounds::{Bounds, Judge, Mode, Pass, Stop},
    cells::{cut, cut_best, place, size, Cell, Forms, Waiting},
    interval::{larger, smaller, Interval},
    steps::{Crossing, Line, Op, Side, Steps},
};
use crate::{region::unit, Uniform};

/// The most patches in one cell.
const MOST_WAYS: usize = 8;

/// The cells that are not clear are cut until their share of the surface is
/// below this. The search can also stop earlier, at the limits below.
const GOOD_UNCLEAR_SHARE: f64 = 1e-7;
/// With a larger share, the formula is refused.
pub(super) const MOST_UNCLEAR_SHARE: f64 = 1e-3;
const MOST_CELLS: usize = 300_000;
const MOST_WORK: usize = 60_000_000;

/// Then the cells are cut more, for speed only, until this share of the
/// candidates gives a point.
const GOOD_SHARE: f64 = 0.8;
const MOST_CELLS_FOR_SPEED: usize = 100_000;
const MOST_WORK_FOR_SPEED: usize = 50_000_000;
/// The step to the other side of a surface that is between two cells, as a
/// share of the box or of the largest coordinate. It is 256 times the rounding
/// error.
const STEP: f64 = 1.0 / (1u64 << 44) as f64;
/// Candidates to measure the share in one patch.
const TRIALS: usize = 6;

/// A part of the surface that is a height above a face of a cell.
#[derive(Debug, Clone)]
pub(super) struct Patch<const D: usize> {
    cell: Cell<D>,
    /// The formula only goes up or only goes down along this axis.
    axis: usize,
    /// The formula with the sides of this patch.
    form: u32,
    /// The surface is never steeper than this: it has at most this many times
    /// the area of the face below it.
    most: f64,
    /// A value that is as close to 0 as rounding allows.
    near_zero: f64,
    /// The step to the other side of a surface that is between two cells.
    step: f64,
    /// Tells for each end of the axis if it is a side of the whole box.
    is_last: [bool; 2],
}

impl<const D: usize> Patch<D> {
    /// The size of the face, times the largest steepness.
    pub fn cover(&self) -> f64 {
        let is_height = std::array::from_fn(|axis| axis == self.axis);
        size(&self.cell, &is_height, |a, b| a - b, |a, b| a * b) * self.most
    }

    /// Tries a uniform point of the face. Returns the point of the surface
    /// above it, the slopes there, and how steep the surface is.
    #[inline]
    fn above(&self, forms: &[Steps], random: &mut Uniform) -> Option<([f64; D], [f64; D], f64)> {
        let [low, high] = &self.cell;
        let steps = &forms[self.form as usize];
        let mut p = *low;
        for i in (0..D).filter(|i| *i != self.axis) {
            p[i] = place(low[i], high[i], random);
        }
        let ends = [low[self.axis], high[self.axis]];
        let line = Line {
            start: p,
            axis: self.axis,
        };
        let Crossing {
            height,
            slopes,
            ends_inside,
        } = steps.cross(line, ends, self.near_zero)?;
        p[self.axis] = height;
        for end in 0..2 {
            // The surface can be exactly between this cell and the next one.
            // It ends the shape only when the sign is different there. Two
            // boxes that share a face have no wall between them.
            if (height - ends[end]).abs() <= self.step && !self.is_last[end] {
                let mut p = p;
                p[self.axis] = ends[end] + [-self.step, self.step][end];
                if (forms[0].value(p) < 0.0) == ends_inside[1 - end] {
                    return None;
                }
            }
        }
        Some((p, slopes, steepness(slopes, slopes[self.axis], self.axis)))
    }

    /// The chance to keep a random point, or nothing when there is none.
    #[cfg(test)]
    pub fn chance(&self, forms: &[Steps], random: &mut Uniform) -> Option<f64> {
        let (_, _, steepness) = self.above(forms, random)?;
        Some(steepness / self.most)
    }

    /// Returns a point of the surface with its normal, or nothing.
    #[inline]
    pub fn candidate(&self, forms: &[Steps], random: &mut Uniform) -> Option<([f64; D], [f64; D])> {
        let (p, slopes, steepness) = self.above(forms, random)?;
        // A steep part has more surface above the same piece of the face.
        (random.unit() * self.most < steepness).then(|| (p, unit(slopes)))
    }
}

/// The area of a small piece of the surface, divided by the area of its shadow
/// on the face: the length of the slope, divided by the slope along the axis.
#[inline]
fn steepness<const D: usize>(slopes: [f64; D], along: f64, axis: usize) -> f64 {
    let mut sum = 1.0;
    for i in (0..D).filter(|i| *i != axis) {
        let ratio = slopes[i] / along;
        sum += ratio * ratio;
    }
    sum.sqrt()
}

/// A cell that the surface can cross.
struct Found<const D: usize> {
    cell: Cell<D>,
    form: u32,
    slopes: Option<[Interval; D]>,
    /// Nothing when the cell is not clear.
    patches: Option<Vec<Patch<D>>>,
}

pub(super) struct Surface<const D: usize> {
    pub patches: Vec<Patch<D>>,
    /// The size of the surface, from the first candidates. It is only an
    /// estimate.
    pub estimate: f64,
    pub unclear: Vec<Cell<D>>,
}

impl<const D: usize> Surface<D> {
    /// The surface must have a size of about `caps` or more, because the sides
    /// of the box have already so much.
    pub fn new(whole: &Cell<D>, caps: f64, forms: &mut Forms, judge: &mut Judge<D>) -> Self {
        let mut search = Search {
            whole: *whole,
            forms,
            judge,
            tie: Pass::default(),
            ways: HashMap::new(),
        };
        let (clear, unclear) = search.find_patches(caps);
        let (patches, estimate) = search.refine(clear);
        Self {
            patches,
            estimate,
            unclear,
        }
    }
}

/// The size of the sides of a cell: an area in 3D, and a length in 2D.
/// A surface that is not folded in the cell is never larger.
pub(super) fn size_of_sides<const D: usize>(cell: &Cell<D>) -> f64 {
    let side = |axis: usize| {
        let is_flat = std::array::from_fn(|i| i == axis);
        2.0 * size(cell, &is_flat, |a, b| a - b, |a, b| a * b)
    };
    (0..D).map(side).sum()
}

struct Search<'a, const D: usize> {
    whole: Cell<D>,
    forms: &'a mut Forms,
    judge: &'a mut Judge<D>,
    tie: Pass<D>,
    /// The ways of each form that was seen until now.
    ways: HashMap<u32, Option<Ways>>,
}

impl<const D: usize> Search<'_, D> {
    /// Cuts the cells that are not clear. Returns the clear cells, and the
    /// cells that are still not clear at the end.
    fn find_patches(&mut self, caps: f64) -> (Vec<Found<D>>, Vec<Cell<D>>) {
        let last_work = self.judge.work + MOST_WORK;
        let mut clear = Vec::new();
        let mut too_small = Vec::new();
        let mut waiting = BinaryHeap::new();
        let (mut cover, mut unclear) = (caps, 0.0);
        let mut counted = f64::INFINITY;
        let mut number = 0;
        let mut parts = vec![(self.whole, 0)];
        loop {
            for (cell, form) in parts.drain(..) {
                let Some(found) = self.look(cell, form) else {
                    continue;
                };
                if let Some(patches) = &found.patches {
                    // The steepness has only a bad bound until now, so a cover
                    // can be huge.
                    let own = patches.iter().map(Patch::cover).sum();
                    cover += smaller(own, size_of_sides(&cell));
                    clear.push(found);
                } else {
                    let key = size_of_sides(&cell);
                    unclear += key;
                    number += 1;
                    waiting.push(Waiting {
                        key,
                        number,
                        item: found,
                    });
                }
            }
            if unclear < counted / 1000.0 {
                unclear = waiting.iter().map(|w: &Waiting<_>| w.key).sum();
                counted = unclear;
            }
            if unclear <= GOOD_UNCLEAR_SHARE * cover
                || clear.len() + waiting.len() >= MOST_CELLS
                || self.judge.work >= last_work
            {
                break;
            }
            let Some(Waiting { key, item, .. }) = waiting.pop() else {
                break;
            };
            unclear -= key;
            match cut_best(&item.cell, item.slopes, &self.whole) {
                Some(halves) => parts.extend(halves.map(|cell| (cell, item.form))),
                None => too_small.push(item.cell),
            }
        }
        too_small.extend(waiting.into_sorted_vec().iter().map(|w| w.item.cell));
        (clear, too_small)
    }

    /// Cuts clear cells until most of the candidates give a point. Returns the
    /// patches and an estimate of the size of the surface.
    fn refine(&mut self, cells: Vec<Found<D>>) -> (Vec<Patch<D>>, f64) {
        let last_work = self.judge.work + MOST_WORK_FOR_SPEED;
        let most_cells = cells.len() + MOST_CELLS_FOR_SPEED;
        let mut random = Uniform::new(0, 0);
        let mut waiting: BinaryHeap<Waiting<(Found<D>, f64, f64)>> = BinaryHeap::new();
        let mut done: Vec<Patch<D>> = Vec::new();
        let (mut cover, mut hits, mut counted) = (0.0, 0.0, f64::INFINITY);
        let (mut cover_of_done, mut hits_of_done) = (0.0, 0.0);
        let mut number = 0;
        let mut parts = cells;
        loop {
            for found in parts.drain(..) {
                let patches = found.patches.as_deref().unwrap_or_default();
                let own: f64 = patches.iter().map(Patch::cover).sum();
                let own_hits = self.measure(patches, &mut random);
                cover += own;
                hits += own_hits;
                number += 1;
                waiting.push(Waiting {
                    // The candidates that this cell wastes.
                    key: own - own_hits,
                    number,
                    item: (found, own, own_hits),
                });
            }
            // After many subtractions, a small sum is only rounding errors.
            if cover < counted / 1000.0 {
                (cover, hits) = (0.0, hits_of_done);
                for Waiting { item, .. } in &waiting {
                    let (_, own, own_hits) = item;
                    cover += own;
                    hits += own_hits;
                }
                cover += cover_of_done;
                counted = cover;
            }
            if hits >= GOOD_SHARE * cover
                || waiting.len() >= most_cells
                || self.judge.work >= last_work
            {
                break;
            }
            let Some(Waiting { item, .. }) = waiting.pop() else {
                break;
            };
            let (found, own, own_hits) = item;
            // Try all the axes, and keep the best cut.
            let width = |axis: usize| found.cell[1][axis] - found.cell[0][axis];
            let mut best: Option<(f64, f64, Vec<Found<D>>)> = None;
            let longest = (0..D).map(width).fold(0.0, larger);
            for axis in (0..D).filter(|axis| 2.0 * width(*axis) >= longest) {
                let Some(halves) = cut(&found.cell, axis, &self.whole) else {
                    continue;
                };
                let halves: Vec<_> = halves
                    .into_iter()
                    .filter_map(|cell| self.look(cell, found.form))
                    .collect();
                let cover_of = |half: &Found<D>| {
                    let patches = half.patches.as_ref()?;
                    Some(patches.iter().map(Patch::cover).sum::<f64>())
                };
                let Some(cover) = halves.iter().map(cover_of).sum::<Option<f64>>() else {
                    continue;
                };
                let is_better = best.as_ref().is_none_or(|(least, widest, _)| {
                    cover < *least || (cover == *least && width(axis) > *widest)
                });
                if is_better {
                    best = Some((cover, width(axis), halves));
                }
            }
            if let Some((_, _, halves)) = best {
                cover -= own;
                hits -= own_hits;
                parts = halves;
            } else {
                cover_of_done += own;
                hits_of_done += own_hits;
                done.extend(found.patches.unwrap_or_default());
            }
        }
        let mut estimate = hits_of_done;
        for Waiting { item, .. } in waiting.into_sorted_vec() {
            estimate += item.2;
            done.extend(item.0.patches.unwrap_or_default());
        }
        (done, estimate)
    }

    /// Estimates the size of the surface in some patches.
    fn measure(&self, patches: &[Patch<D>], random: &mut Uniform) -> f64 {
        let hits = |patch: &Patch<D>| -> f64 {
            let steepness = (0..TRIALS)
                .filter_map(|_| patch.above(&self.forms.all, random))
                .map(|(_, _, steepness)| steepness)
                .filter(|steepness| steepness.is_finite());
            steepness.sum::<f64>() / TRIALS as f64 / patch.most * patch.cover()
        };
        patches.iter().map(hits).sum()
    }

    /// Looks for the surface in a cell. Returns nothing when it is proven that
    /// it is not there.
    fn look(&mut self, cell: Cell<D>, form: u32) -> Option<Found<D>> {
        let not_clear = |form, slopes| {
            Some(Found {
                cell,
                form,
                slopes,
                patches: None,
            })
        };
        let Ok(bounds) = self.judge.run(&self.forms.all[form as usize], &cell) else {
            return not_clear(form, None);
        };
        if has_one_sign(bounds.value) {
            return None;
        }
        let form = self.forms.shorten(form, &self.judge.pass);
        let slopes = Some(bounds.slopes);
        let steps = &self.forms.all[form as usize];
        if !steps.ops.iter().any(|op| op.has_sides()) {
            let patch = best_patch(&self.whole, cell, form, &bounds);
            return match patch {
                Some(patch) => Some(Found {
                    cell,
                    form,
                    slopes,
                    patches: Some(vec![patch]),
                }),
                None => not_clear(form, slopes),
            };
        }
        let Some(ways) = self.ways(form) else {
            return not_clear(form, slopes);
        };
        let mut found = Vec::new();
        for way in ways.iter() {
            match self.look_at_way(&cell, form, way) {
                Ok(way) => found.extend(way),
                Err(NotClear) => return not_clear(form, slopes),
            }
        }
        let steps = &self.forms.all[form as usize];
        self.judge.work += found.len() * found.len() * steps.places();
        if !are_apart(&mut self.tie, steps, &cell, &found) {
            return not_clear(form, slopes);
        }
        let patches: Option<Vec<_>> = found
            .into_iter()
            .map(|way| best_patch(&self.whole, cell, way.form, &way.bounds))
            .collect();
        match patches {
            // The surface is not there: this is a proof too.
            Some(patches) if patches.is_empty() => None,
            patches => Some(Found {
                cell,
                form,
                slopes,
                patches,
            }),
        }
    }

    /// Lists the ways to choose the sides, and the short form for each one.
    fn ways(&mut self, form: u32) -> Option<Ways> {
        if let Some(ways) = self.ways.get(&form) {
            return ways.clone();
        }
        let steps = self.forms.all[form as usize].clone();
        let ways = ways(&steps).map(|ways| {
            let ways = ways.into_iter().map(|sides| {
                let short = steps.choose_and_check(|i| side_of(&sides, i));
                (sides, self.forms.add(short))
            });
            Rc::new(ways.collect())
        });
        self.ways.insert(form, ways.clone());
        ways
    }

    /// Looks for the surface where the given sides win. Returns nothing when
    /// it is not there.
    fn look_at_way(
        &mut self,
        cell: &Cell<D>,
        form: u32,
        (sides, short): &(Sides, u32),
    ) -> Result<Option<Way<D>>, NotClear> {
        // These slopes are right in the whole cell, also where another side
        // wins. The search for a crossing needs this.
        let bounds = self
            .judge
            .run(&self.forms.all[*short as usize], cell)
            .map_err(|_| NotClear)?;
        if has_one_sign(bounds.value) {
            return Ok(None);
        }
        let steps = &self.forms.all[form as usize];
        self.judge.work += steps.places();
        let value = value_where(&mut self.tie, steps, cell, sides, None)?;
        let is_there = value.is_some_and(|value| !has_one_sign(value));
        Ok(is_there.then_some(Way {
            form: *short,
            sides: sides.clone(),
            bounds,
        }))
    }
}

/// The side of each operation that has two.
type Sides = Vec<(u16, Side)>;

/// All the ways to choose the sides, and the short form of each one.
type Ways = Rc<Vec<(Sides, u32)>>;

/// The formula in a cell, where the given sides win.
struct Way<const D: usize> {
    form: u32,
    sides: Sides,
    bounds: Bounds<D>,
}

/// Tells if the surfaces of all these ways meet only in lines.
///
/// Where the two sides of an operation are equal, one way takes over from
/// another one. When this is a whole piece of the surface, both could give the
/// same points, or the formula could be 0 without a change of sign.
fn are_apart<const D: usize>(
    pass: &mut Pass<D>,
    steps: &Steps,
    cell: &Cell<D>,
    ways: &[Way<D>],
) -> bool {
    let mut are_apart = |a: &Way<D>, b: &Way<D>| {
        if are_never_parallel(&a.bounds.slopes, &b.bounds.slopes) {
            return true;
        }
        let ties: Vec<_> = a
            .sides
            .iter()
            .filter(|(op, side)| {
                side_of(&b.sides, *op as usize).is_some_and(|other| other != *side)
            })
            .collect();
        // One tie that is not there, or that is only a line, is enough.
        ties.iter().any(|(op, _)| {
            let value = value_where(pass, steps, cell, &a.sides, Some(*op));
            // Here 0 itself is not a proof: the surface would be the tie.
            value.is_ok_and(|value| value.is_none_or(|value| !value.holds(0.0)))
        }) || (pass.run(steps, cell).is_ok()
            && ties.iter().any(|(op, _)| {
                let slopes = pass.slopes_of_tie(steps, *op as usize);
                are_never_parallel(&slopes, &a.bounds.slopes)
            }))
    };
    let mut pairs = ways
        .iter()
        .enumerate()
        .flat_map(|(i, a)| ways[..i].iter().map(move |b| (a, b)));
    pairs.all(|(a, b)| are_apart(a, b))
}

fn side_of(sides: &[(u16, Side)], op: usize) -> Option<Side> {
    let own = sides.iter().find(|(own, _)| *own as usize == op);
    own.map(|(_, side)| *side)
}

/// The bounds of the value where all these sides win. One operation can be at
/// its tie, where its two sides are equal. Returns nothing when this is
/// nowhere in the cell.
fn value_where<const D: usize>(
    pass: &mut Pass<D>,
    steps: &Steps,
    [low, high]: &Cell<D>,
    sides: &[(u16, Side)],
    at_tie: Option<u16>,
) -> Result<Option<Interval>, NotClear> {
    let mode = |i: usize| match side_of(sides, i) {
        _ if at_tie == Some(i as u16) => Mode::Tie,
        Some(side) => Mode::Wins(side),
        None => Mode::Open,
    };
    match pass.run_with(steps, low, high, mode) {
        Ok(bounds) => Ok(Some(bounds.value)),
        Err(Stop::NoPoint) => Ok(None),
        Err(Stop::Wrong(_)) => Err(NotClear),
    }
}

/// The surface in this cell needs smaller cells.
struct NotClear;

/// Tells if the formula is nowhere negative, or negative everywhere. This is
/// the same rule as for a crossing.
fn has_one_sign(value: Interval) -> bool {
    value.low >= 0.0 || value.high < 0.0
}

/// Tells if two slopes are never along the same line. Then two surfaces with
/// these slopes meet only in lines.
fn are_never_parallel<const D: usize>(a: &[Interval; D], b: &[Interval; D]) -> bool {
    (0..D).any(|i| {
        (0..i).any(|j| {
            let turn = a[i].mul(b[j]).sub(a[j].mul(b[i]));
            turn.low > 0.0 || turn.high < 0.0
        })
    })
}

/// Lists all the ways to choose a side in each operation that has two. Sides
/// that the result does not need are left out. So at each point, exactly one
/// way fits. Returns nothing when there are too many ways.
fn ways(steps: &Steps) -> Option<Vec<Sides>> {
    let first = steps.first();
    let mut done = Vec::new();
    let mut open: Vec<Sides> = vec![Vec::new()];
    while let Some(sides) = open.pop() {
        // Go back from the result, through the sides that are chosen.
        let mut is_needed = vec![false; steps.places()];
        is_needed[steps.result as usize] = true;
        let mut free = None;
        for (i, op) in steps.ops.iter().enumerate().rev() {
            if !is_needed[first + i] && !matches!(op, Op::Sin(_)) {
                continue;
            }
            if matches!(op, Op::Sin(_)) && !is_needed[first + i] && !is_needed[first + i + 1] {
                continue;
            }
            let (a, b) = op.inputs();
            let b = b.unwrap_or(a);
            if op.has_sides() {
                match side_of(&sides, i) {
                    Some(Side::First) => is_needed[a as usize] = true,
                    Some(Side::Second) => is_needed[b as usize] = true,
                    None => {
                        free = Some(i as u16);
                        break;
                    }
                }
            } else {
                is_needed[a as usize] = true;
                is_needed[b as usize] = true;
            }
        }
        match free {
            Some(op) => open.extend([Side::Second, Side::First].map(|side| {
                let mut sides = sides.clone();
                sides.push((op, side));
                sides
            })),
            None => done.push(sides),
        }
        if done.len() + open.len() > MOST_WAYS {
            return None;
        }
    }
    Some(done)
}

/// Chooses the axis that wastes the fewest candidates. Returns nothing when
/// the slope can be 0 along each axis.
fn best_patch<const D: usize>(
    whole: &Cell<D>,
    cell: Cell<D>,
    form: u32,
    bounds: &Bounds<D>,
) -> Option<Patch<D>> {
    if !bounds.value.is_finite() {
        return None;
    }
    let patch = |axis: usize| {
        let least = bounds.slopes[axis].least();
        let most_slopes = bounds.slopes.map(Interval::most);
        // The slopes at a point are computed in another order than the
        // bounds. So their last digits can be different.
        let most = steepness(most_slopes, least, axis) * (1.0 + 1e-12);
        let largest = larger(cell[0][axis].abs(), cell[1][axis].abs());
        let patch = Patch {
            cell,
            axis,
            form,
            most,
            step: larger(whole[1][axis] - whole[0][axis], largest) * STEP,
            is_last: [0, 1].map(|end| cell[end][axis] == whole[end][axis]),
            near_zero: larger(least * largest * f64::EPSILON, bounds.error),
        };
        (least > 0.0 && most.is_finite()).then(|| (patch.cover(), patch))
    };
    (0..D)
        .filter_map(patch)
        .reduce(|best, other| if other.0 < best.0 { other } else { best })
        .map(|(_, patch)| patch)
}

/// The largest side of some cells.
pub(super) fn largest_side<const D: usize>(cells: &[Cell<D>]) -> f64 {
    let sides = cells
        .iter()
        .flat_map(|[low, high]| (0..D).map(|axis| high[axis] - low[axis]));
    sides.fold(0.0, larger)
}
