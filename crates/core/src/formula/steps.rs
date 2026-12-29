//! A formula as a flat list of steps, and its value and slopes at a point.

use std::cell::Cell;

use super::{
    interval::{larger, sin_cos, smaller, Interval},
    root::crossing,
};

/// One operation. The numbers are the places of its inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Op {
    Add(u16, u16),
    Sub(u16, u16),
    Mul(u16, u16),
    Div(u16, u16),
    Neg(u16),
    Square(u16),
    Sqrt(u16),
    Abs(u16),
    Min(u16, u16),
    Max(u16, u16),
    /// Gives the sine, and also the cosine at the next place.
    Sin(u16),
    /// Always comes just after the sine of the same angle.
    Cos(u16),
}

impl Op {
    pub fn inputs(self) -> (u16, Option<u16>) {
        match self {
            Self::Add(a, b)
            | Self::Sub(a, b)
            | Self::Mul(a, b)
            | Self::Div(a, b)
            | Self::Min(a, b)
            | Self::Max(a, b) => (a, Some(b)),
            Self::Neg(a)
            | Self::Square(a)
            | Self::Sqrt(a)
            | Self::Abs(a)
            | Self::Sin(a)
            | Self::Cos(a) => (a, None),
        }
    }

    fn with_inputs(self, change: impl Fn(u16) -> u16) -> Self {
        match self {
            Self::Add(a, b) => Self::Add(change(a), change(b)),
            Self::Sub(a, b) => Self::Sub(change(a), change(b)),
            Self::Mul(a, b) => Self::Mul(change(a), change(b)),
            Self::Div(a, b) => Self::Div(change(a), change(b)),
            Self::Min(a, b) => Self::Min(change(a), change(b)),
            Self::Max(a, b) => Self::Max(change(a), change(b)),
            Self::Neg(a) => Self::Neg(change(a)),
            Self::Square(a) => Self::Square(change(a)),
            Self::Sqrt(a) => Self::Sqrt(change(a)),
            Self::Abs(a) => Self::Abs(change(a)),
            Self::Sin(a) => Self::Sin(change(a)),
            Self::Cos(a) => Self::Cos(change(a)),
        }
    }

    /// Tells if the operation takes one of two sides.
    pub fn has_sides(self) -> bool {
        matches!(self, Self::Abs(_) | Self::Min(..) | Self::Max(..))
    }
}

/// The side that wins in a minimum, a maximum or an absolute value. For
/// `abs(u)`, the first side is `u` and the second side is `-u`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Side {
    First,
    Second,
}

/// A number of the formula. Sums of numbers are done only once, and then the
/// bounds hold the exact result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Constant {
    pub value: f64,
    pub bounds: Interval,
}

/// The places hold the coordinates, then the constants, then the results of
/// the operations.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Steps {
    pub axes: usize,
    pub constants: Vec<Constant>,
    pub ops: Vec<Op>,
    /// Where each operation is in the text.
    pub positions: Vec<u32>,
    pub result: u16,
    /// The operations after this one are only for the checks.
    pub needed: usize,
    /// What must be true at a point, so that the chosen sides win there.
    checks: Vec<Check>,
    /// For each axis, the operations that change with this coordinate.
    moving: [Vec<u16>; 3],
}

/// The first number must be at least the second one, or it must not be. The
/// second number is 0 when it has no place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Check {
    above: u16,
    below: Option<u16>,
    is_true: bool,
}

/// Everything that is different between two forms of a formula.
pub(super) type Key = (Vec<Op>, Vec<u64>, u16, usize, Vec<KeyOfCheck>);
type KeyOfCheck = (u16, Option<u16>, bool);

/// A line along one axis.
pub(super) struct Line<const D: usize> {
    /// The coordinate along the axis does not count.
    pub start: [f64; D],
    pub axis: usize,
}

/// The place where a line crosses the surface.
pub(super) struct Crossing<const D: usize> {
    pub height: f64,
    pub slopes: [f64; D],
    /// Tells for each end of the line if it is inside.
    pub ends_inside: [bool; 2],
}

/// Marks the places that the marked places need.
fn need_inputs(ops: &[Op], first: usize, is_needed: &mut [bool]) {
    for (i, op) in ops.iter().enumerate().rev() {
        // A sine and its cosine stay together.
        if matches!(op, Op::Sin(_)) {
            is_needed[first + i] |= is_needed[first + i + 1];
            is_needed[first + i + 1] = is_needed[first + i];
        }
        if is_needed[first + i] {
            let (a, b) = op.inputs();
            is_needed[a as usize] = true;
            is_needed[b.unwrap_or(a) as usize] = true;
        }
    }
}

/// Calls a function with room for all the places. A power of two makes the
/// check of each place almost free.
macro_rules! with_room {
    ($steps:expr, $name:ident($($input:expr),*)) => {
        match $steps.places() {
            0..=32 => $steps.$name::<32, D>($($input),*),
            33..=128 => $steps.$name::<128, D>($($input),*),
            129..=512 => $steps.$name::<512, D>($($input),*),
            _ => $steps.$name::<{ MOST_PLACES }, D>($($input),*),
        }
    };
}

/// It must hold the coordinates, the constants and the operations.
pub(super) const MOST_PLACES: usize = 2048;

impl Steps {
    pub fn new(
        axes: usize,
        constants: Vec<Constant>,
        ops: Vec<Op>,
        positions: Vec<u32>,
        result: u16,
    ) -> Self {
        let first = axes + constants.len();
        let moving = std::array::from_fn(|axis| {
            let mut moves = vec![false; first + ops.len()];
            if axis < axes {
                moves[axis] = true;
            }
            for (i, op) in ops.iter().enumerate() {
                let (a, b) = op.inputs();
                moves[first + i] = moves[a as usize] || moves[b.unwrap_or(a) as usize];
            }
            (0..ops.len() as u16)
                .filter(|i| moves[first + *i as usize])
                .collect()
        });
        let ops_count = ops.len();
        Self {
            axes,
            constants,
            ops,
            positions,
            result,
            needed: ops_count,
            checks: Vec::new(),
            moving,
        }
    }

    pub fn key(&self) -> Key {
        let constants = self.constants.iter().map(|c| c.value.to_bits());
        let checks = self.checks.iter().map(|c| (c.above, c.below, c.is_true));
        (
            self.ops.clone(),
            constants.collect(),
            self.result,
            self.needed,
            checks.collect(),
        )
    }

    /// The place of the first operation.
    pub fn first(&self) -> usize {
        self.axes + self.constants.len()
    }

    pub fn places(&self) -> usize {
        self.first() + self.ops.len()
    }

    /// Takes the side that is given for some operations, and keeps only the
    /// steps that the result still needs.
    pub fn choose(&self, side: impl Fn(usize) -> Option<Side>) -> Self {
        self.rebuild(side, false)
    }

    /// Like [`Steps::choose`], and also keeps what tells if these sides win at
    /// a point. [`Steps::cross`] uses it.
    pub fn choose_and_check(&self, side: impl Fn(usize) -> Option<Side>) -> Self {
        self.rebuild(side, true)
    }

    fn rebuild(&self, side: impl Fn(usize) -> Option<Side>, has_checks: bool) -> Self {
        let first = self.first();
        // The place that has the value of each old place.
        let mut same: Vec<u16> = (0..self.places() as u16).collect();
        let mut ops = self.ops.clone();
        let mut checks = Vec::new();
        for (i, op) in ops.iter_mut().enumerate() {
            *op = op.with_inputs(|input| same[input as usize]);
            let Some(side) = side(i) else {
                continue;
            };
            let (a, b) = op.inputs();
            let is_first = side == Side::First;
            let (above, below) = match *op {
                Op::Min(..) => (b.unwrap_or(a), Some(a)),
                Op::Max(..) | Op::Abs(_) => (a, b),
                _ => continue,
            };
            checks.push(Check {
                above,
                below,
                is_true: is_first,
            });
            match b {
                Some(b) => same[first + i] = if is_first { a } else { b },
                None if is_first => same[first + i] = a,
                None => *op = Op::Neg(a),
            }
        }
        if !has_checks {
            checks.clear();
        }

        let mut is_needed = vec![false; self.places()];
        let result = same[self.result as usize] as usize;
        is_needed[result] = true;
        need_inputs(&ops, first, &mut is_needed);
        let mut is_kept = is_needed.clone();
        for check in &checks {
            is_kept[check.above as usize] = true;
            is_kept[check.below.unwrap_or(check.above) as usize] = true;
        }
        need_inputs(&ops, first, &mut is_kept);

        // The coordinates, the constants, the needed steps, then the others.
        let steps = first..self.places();
        let order: Vec<usize> = (0..self.axes)
            .chain((self.axes..first).filter(|i| is_kept[*i]))
            .chain(steps.clone().filter(|i| is_needed[*i]))
            .chain(steps.filter(|i| is_kept[*i] && !is_needed[*i]))
            .collect();
        let mut new = vec![0; self.places()];
        for (place, old) in order.iter().enumerate() {
            new[*old] = place as u16;
        }
        let place_of = |old: u16| new[old as usize];
        let kept_ops = || order.iter().filter(|i| **i >= first).map(|i| i - first);
        let constants = order[self.axes..].iter().take_while(|i| **i < first);
        let mut short = Self::new(
            self.axes,
            constants.map(|i| self.constants[i - self.axes]).collect(),
            kept_ops().map(|i| ops[i].with_inputs(place_of)).collect(),
            kept_ops().map(|i| self.positions[i]).collect(),
            new[result],
        );
        short.needed = kept_ops().filter(|i| is_needed[first + i]).count();
        for moving in &mut short.moving {
            moving.retain(|i| (*i as usize) < short.needed);
        }
        short.checks = checks
            .into_iter()
            .map(|check| Check {
                above: place_of(check.above),
                below: check.below.map(place_of),
                ..check
            })
            .collect();
        short
    }

    #[inline]
    pub fn value<const D: usize>(&self, p: [f64; D]) -> f64 {
        with_room!(self, value_in(p))
    }

    /// Returns the slope along each axis. Where two sides of a minimum are
    /// equal, it is the slope of the first one.
    #[cfg(test)]
    pub fn slopes<const D: usize>(&self, p: [f64; D]) -> [f64; D] {
        with_room!(self, slopes_in(p))
    }

    /// Looks for the only place on a line where the sign changes. Returns the
    /// coordinate of this place and the slopes there. Returns nothing when
    /// there is no such place, or when another side wins there.
    ///
    /// A value of `near_zero` is good enough.
    #[inline]
    pub fn cross<const D: usize>(
        &self,
        line: Line<D>,
        ends: [f64; 2],
        near_zero: f64,
    ) -> Option<Crossing<D>> {
        with_room!(self, cross_in(line, ends, near_zero))
    }

    #[cfg(test)]
    fn slopes_in<const N: usize, const D: usize>(&self, p: [f64; D]) -> [f64; D] {
        self.slopes_from(&self.run::<N, D>(p))
    }

    #[inline]
    fn value_in<const N: usize, const D: usize>(&self, p: [f64; D]) -> f64 {
        self.run::<N, D>(p)[self.result as usize % N]
    }

    #[inline]
    fn cross_in<const N: usize, const D: usize>(
        &self,
        Line { start, axis }: Line<D>,
        ends: [f64; 2],
        near_zero: f64,
    ) -> Option<Crossing<D>> {
        // Most of the steps do not change along the line. So they are done
        // only once.
        let mut p = start;
        p[axis] = ends[0];
        let mut v = self.run::<N, D>(p);
        let value_at_start = v[self.result as usize % N];
        let last = Cell::new(ends[0]);
        let mut at = |height: f64| {
            last.set(height);
            v[axis] = height;
            for i in &self.moving[axis] {
                self.step(*i as usize, &mut v);
            }
            v[self.result as usize % N]
        };
        let values = [value_at_start, at(ends[1])];
        // A crossing exactly between two cells must count in only one of them.
        // Both cells see the same value there, so this rule is enough.
        if (values[0] < 0.0) == (values[1] < 0.0) {
            return None;
        }
        let found = crossing(&mut at, ends, values, near_zero);
        if last.get() != found {
            at(found);
        }
        for i in self.needed..self.ops.len() {
            self.step(i, &mut v);
        }
        let is_right = |check: &Check| {
            let value = |place: u16| v[place as usize % N];
            (value(check.above) >= check.below.map_or(0.0, value)) == check.is_true
        };
        if !self.checks.iter().all(is_right) {
            return None;
        }
        Some(Crossing {
            height: found,
            slopes: self.slopes_from(&v),
            ends_inside: values.map(|value| value < 0.0),
        })
    }

    #[inline]
    fn run<const N: usize, const D: usize>(&self, p: [f64; D]) -> [f64; N] {
        let mut v = [0.0; N];
        v[..D].copy_from_slice(&p);
        for (place, constant) in v[D..].iter_mut().zip(&self.constants) {
            *place = constant.value;
        }
        for i in 0..self.needed {
            self.step(i, &mut v);
        }
        v
    }

    /// Does one operation, from the results of the ones before it.
    #[inline(always)]
    fn step<const N: usize>(&self, i: usize, v: &mut [f64; N]) {
        let own = self.first() + i;
        let at = |place: u16| v[place as usize % N];
        v[own % N] = match self.ops[i] {
            Op::Add(a, b) => at(a) + at(b),
            Op::Sub(a, b) => at(a) - at(b),
            Op::Mul(a, b) => at(a) * at(b),
            // Adding 0 changes a negative zero into a normal one.
            Op::Div(a, b) => at(a) / (at(b) + 0.0),
            Op::Neg(a) => -at(a),
            Op::Square(a) => at(a) * at(a),
            Op::Sqrt(a) => at(a).sqrt(),
            Op::Abs(a) => at(a).abs(),
            Op::Min(a, b) => smaller(at(a), at(b)),
            Op::Max(a, b) => larger(at(a), at(b)),
            Op::Sin(a) => {
                let (sin, cos) = sin_cos(at(a));
                v[(own + 1) % N] = cos;
                sin
            }
            Op::Cos(_) => return,
        };
    }

    /// Goes back from the result to the coordinates. Each step passes its
    /// share of the slope to its inputs.
    #[inline]
    fn slopes_from<const N: usize, const D: usize>(&self, v: &[f64; N]) -> [f64; D] {
        let mut slope = [0.0; N];
        slope[self.result as usize % N] = 1.0;
        let first = self.first();
        for (i, op) in self.ops[..self.needed].iter().enumerate().rev() {
            let own = slope[(first + i) % N];
            let at = |place: u16| v[place as usize % N];
            let mut pass = |place: u16, share: f64| slope[place as usize % N] += share;
            match *op {
                Op::Add(a, b) => {
                    pass(a, own);
                    pass(b, own);
                }
                Op::Sub(a, b) => {
                    pass(a, own);
                    pass(b, -own);
                }
                Op::Mul(a, b) => {
                    pass(a, own * at(b));
                    pass(b, own * at(a));
                }
                Op::Div(a, b) => {
                    let share = own / at(b);
                    pass(a, share);
                    pass(b, -share * v[(first + i) % N]);
                }
                Op::Neg(a) => pass(a, -own),
                Op::Square(a) => pass(a, 2.0 * at(a) * own),
                Op::Sqrt(a) => pass(a, own / (2.0 * v[(first + i) % N])),
                Op::Abs(a) => pass(a, if at(a) >= 0.0 { own } else { -own }),
                Op::Min(a, b) => pass(if at(a) <= at(b) { a } else { b }, own),
                Op::Max(a, b) => pass(if at(a) >= at(b) { a } else { b }, own),
                Op::Sin(a) => {
                    let (sin, cos) = (v[(first + i) % N], v[(first + i + 1) % N]);
                    let own_of_cos = slope[(first + i + 1) % N];
                    slope[a as usize % N] += own * cos - own_of_cos * sin;
                }
                Op::Cos(_) => {}
            }
        }
        std::array::from_fn(|axis| slope[axis])
    }
}
