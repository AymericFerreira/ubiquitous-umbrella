//! Bounds of a formula and of its slopes in a whole box.

use super::{
    error::FormulaError,
    interval::{larger, smaller, Interval, LARGEST_ANGLE, SIN_ERROR},
    steps::{Op, Side, Steps},
};

/// What is proven about a step for all the points of a box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Bounds<const D: usize> {
    /// Holds the exact value, and also the value that an `f64` gives.
    pub value: Interval,
    /// The largest distance between these two values.
    pub error: f64,
    /// The slope along each axis. In a corner or on an edge, it holds the
    /// slopes of all the sides that meet there.
    pub slopes: [Interval; D],
}

/// What to do with an operation that has two sides.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Mode {
    /// Both sides are possible.
    Open,
    /// Only the points where this side wins count.
    Wins(Side),
    /// Only the points where the two sides are equal count.
    Tie,
}

pub(super) enum Stop {
    /// An operation can have no result somewhere in the box.
    Wrong(FormulaError),
    /// The mode of an operation fits no point of the box.
    NoPoint,
}

/// Goes through the steps. It keeps its memory for the next time.
pub(super) struct Pass<const D: usize> {
    places: Vec<Bounds<D>>,
}

impl<const D: usize> Default for Pass<D> {
    fn default() -> Self {
        Self { places: Vec::new() }
    }
}

/// The rounding error of a result.
#[inline]
fn rounding(value: Interval) -> f64 {
    value.most() * f64::EPSILON + f64::MIN_POSITIVE
}

/// Is a little larger than 1. The errors are not rounded up at each step.
const MARGIN: f64 = 1.0 + 1e-10;

impl<const D: usize> Pass<D> {
    pub fn run(
        &mut self,
        steps: &Steps,
        [low, high]: &[impl AsRef<[f64]>; 2],
    ) -> Result<Bounds<D>, FormulaError> {
        self.run_with(steps, low.as_ref(), high.as_ref(), |_| Mode::Open)
            .map_err(|stop| match stop {
                Stop::Wrong(error) => error,
                Stop::NoPoint => FormulaError::NothingInside,
            })
    }

    /// Only the value respects the modes. The slopes are for the whole box.
    pub fn run_with(
        &mut self,
        steps: &Steps,
        low: &[f64],
        high: &[f64],
        mode: impl Fn(usize) -> Mode,
    ) -> Result<Bounds<D>, Stop> {
        let places = &mut self.places;
        places.clear();
        for axis in 0..steps.axes {
            let one_if = |is_own: bool| Interval::point(f64::from(u8::from(is_own)));
            places.push(Bounds {
                value: Interval::new(low[axis], high[axis]),
                error: 0.0,
                slopes: std::array::from_fn(|i| one_if(i == axis)),
            });
        }
        places.extend(steps.constants.iter().map(|c| Bounds {
            value: c.bounds,
            error: c.bounds.high - c.bounds.low,
            slopes: [Interval::ZERO; D],
        }));
        for (i, op) in steps.ops[..steps.needed].iter().enumerate() {
            let (a, b) = op.inputs();
            let a = places[a as usize];
            let b = b.map_or(a, |b| places[b as usize]);
            let position = steps.positions[i] as usize;
            let result = match *op {
                Op::Sin(_) => {
                    if a.value.most() > LARGEST_ANGLE {
                        return Err(Stop::Wrong(FormulaError::AngleTooLarge { position }));
                    }
                    let (sin, cos) = a.value.sin_cos();
                    let error = (a.error + SIN_ERROR) * MARGIN;
                    places.push(Bounds {
                        value: sin,
                        error,
                        slopes: a.slopes.map(|slope| cos.mul_fast(slope)),
                    });
                    Bounds {
                        value: cos,
                        error,
                        slopes: a.slopes.map(|slope| sin.neg().mul_fast(slope)),
                    }
                }
                Op::Cos(_) => continue,
                _ => step(*op, &a, &b, position, mode(i))?,
            };
            places.push(result);
        }
        Ok(places[steps.result as usize])
    }

    /// Returns the side that wins in the whole box of the last run.
    pub fn winner(&self, steps: &Steps, op: usize) -> Option<Side> {
        let value = |place: u16| self.places[place as usize].value;
        winner(steps.ops[op], value)
    }

    /// The slopes of the first side minus the second side, in the last run.
    pub fn slopes_of_tie(&self, steps: &Steps, op: usize) -> [Interval; D] {
        let slopes = |place: u16| self.places[place as usize].slopes;
        match steps.ops[op].inputs() {
            (a, Some(b)) => {
                let (a, b) = (slopes(a), slopes(b));
                std::array::from_fn(|i| a[i].sub(b[i]))
            }
            // `abs(u)` has the sides `u` and `-u`.
            (a, None) => slopes(a),
        }
    }
}

fn winner(op: Op, value: impl Fn(u16) -> Interval) -> Option<Side> {
    // For `max`, the first side wins when a >= b.
    let (above, below) = match op {
        Op::Max(a, b) => (value(a), value(b)),
        Op::Min(a, b) => (value(b), value(a)),
        Op::Abs(a) => (value(a), Interval::ZERO),
        _ => return None,
    };
    if above.low >= below.high {
        Some(Side::First)
    } else if above.high < below.low {
        Some(Side::Second)
    } else {
        None
    }
}

#[inline]
fn step<const D: usize>(
    op: Op,
    a: &Bounds<D>,
    b: &Bounds<D>,
    position: usize,
    mode: Mode,
) -> Result<Bounds<D>, Stop> {
    let is_infinite = |v: Interval| !v.is_finite();
    let too_large = Err(Stop::Wrong(FormulaError::ResultTooLarge { position }));
    let (value, error, slopes) = match op {
        Op::Add(..) => {
            let is_wrong =
                |a: Interval, b: Interval| a.high == f64::INFINITY && b.low == f64::NEG_INFINITY;
            if is_wrong(a.value, b.value) || is_wrong(b.value, a.value) {
                return too_large;
            }
            let slopes = std::array::from_fn(|i| a.slopes[i].add_fast(b.slopes[i]));
            (a.value.add(b.value), a.error + b.error, slopes)
        }
        Op::Sub(..) => {
            let is_wrong = (a.value.high == f64::INFINITY && b.value.high == f64::INFINITY)
                || (a.value.low == f64::NEG_INFINITY && b.value.low == f64::NEG_INFINITY);
            if is_wrong {
                return too_large;
            }
            let slopes = std::array::from_fn(|i| a.slopes[i].add_fast(b.slopes[i].neg()));
            (a.value.sub(b.value), a.error + b.error, slopes)
        }
        Op::Mul(..) => {
            if (is_infinite(a.value) && b.value.holds(0.0))
                || (is_infinite(b.value) && a.value.holds(0.0))
            {
                return too_large;
            }
            let error = a.error * b.value.most() + b.error * a.value.most();
            let slopes = std::array::from_fn(|i| {
                let (from_a, from_b) =
                    (a.slopes[i].mul_fast(b.value), b.slopes[i].mul_fast(a.value));
                from_a.add_fast(from_b)
            });
            (a.value.mul(b.value), error, slopes)
        }
        Op::Div(..) => {
            let Some(value) = a.value.div(b.value) else {
                return Err(Stop::Wrong(FormulaError::DivisionByZero { position }));
            };
            let least = b.value.least();
            let error = (a.error * b.value.most() + b.error * a.value.most()) / (least * least);
            let slopes = std::array::from_fn(|i| {
                let top = a.slopes[i].add_fast(value.mul_fast(b.slopes[i]).neg());
                if top == Interval::ZERO {
                    return top;
                }
                top.div(b.value).unwrap_or(Interval::ALL)
            });
            (value, error, slopes)
        }
        Op::Neg(_) => (a.value.neg(), a.error, a.slopes.map(Interval::neg)),
        Op::Square(_) => {
            let double = a.value.add(a.value);
            let slopes = a.slopes.map(|slope| double.mul_fast(slope));
            (a.value.square(), 2.0 * a.value.most() * a.error, slopes)
        }
        Op::Sqrt(_) => {
            if a.value.low < 0.0 {
                return Err(Stop::Wrong(FormulaError::NegativeRoot { position }));
            }
            let value = a.value.sqrt();
            // Near 0 a root changes fast, but its error is at most the root of
            // the error.
            let error = smaller(a.error / (2.0 * value.low), a.error.sqrt());
            let double = value.add(value);
            let slopes = a.slopes.map(|slope| {
                if slope == Interval::ZERO {
                    return slope;
                }
                slope.div(double).unwrap_or(Interval::ALL)
            });
            (value, if a.error == 0.0 { 0.0 } else { error }, slopes)
        }
        Op::Abs(_) | Op::Min(..) | Op::Max(..) => return sides(op, a, b, mode),
        // They have their own place in the loop.
        Op::Sin(_) | Op::Cos(_) => return too_large,
    };
    Ok(Bounds {
        value,
        error: checked((error + rounding(value)) * MARGIN),
        slopes,
    })
}

/// An error that is not a number means that nothing is known.
fn checked(error: f64) -> f64 {
    if error >= 0.0 {
        error
    } else {
        f64::INFINITY
    }
}

fn sides<const D: usize>(
    op: Op,
    a: &Bounds<D>,
    b: &Bounds<D>,
    mode: Mode,
) -> Result<Bounds<D>, Stop> {
    // `abs(u)` is the larger one of `u` and `-u`.
    let other = match op {
        Op::Abs(_) => Bounds {
            value: a.value.neg(),
            slopes: a.slopes.map(Interval::neg),
            ..*a
        },
        _ => *b,
    };
    let (first, second) = (a.value, other.value);
    let is_min = matches!(op, Op::Min(..));
    let open = match op {
        Op::Abs(_) => first.abs(),
        Op::Min(..) => first.min(second),
        _ => first.max(second),
    };
    let value = match mode {
        Mode::Open => Some(open),
        Mode::Wins(side) => {
            let (winner, loser) = match side {
                Side::First => (first, second),
                Side::Second => (second, first),
            };
            winner.common(if is_min {
                Interval::new(f64::NEG_INFINITY, loser.high)
            } else {
                Interval::new(loser.low, f64::INFINITY)
            })
        }
        Mode::Tie => first.common(second),
    };
    // Where `u` and `-u` are equal, they are 0.
    let zero = if matches!(op, Op::Abs(_)) && mode != Mode::Open {
        let limit = if mode == Mode::Tie {
            0.0
        } else {
            f64::INFINITY
        };
        Interval::new(0.0, limit)
    } else {
        Interval::ALL
    };
    let value = value.and_then(|v| v.common(zero)).ok_or(Stop::NoPoint)?;
    let slopes = match winner(op, |place| {
        let (a_place, _) = op.inputs();
        if place == a_place {
            first
        } else {
            second
        }
    }) {
        Some(Side::First) => a.slopes,
        Some(Side::Second) => other.slopes,
        None => std::array::from_fn(|i| a.slopes[i].hull(other.slopes[i])),
    };
    Ok(Bounds {
        value,
        error: larger(a.error, other.error),
        slopes,
    })
}

/// Finds better bounds with the slopes.
///
/// The value in the middle of the box is known well. From there, the value
/// changes at most by the largest slope times the distance. In a small box,
/// this is much better than to follow the steps, because the same coordinate
/// is often there many times.
#[derive(Default)]
pub(super) struct Judge<const D: usize> {
    pub pass: Pass<D>,
    middle: Pass<0>,
    /// All the steps until now, to limit the work.
    pub work: usize,
}

impl<const D: usize> Judge<D> {
    pub fn run(&mut self, steps: &Steps, cell: &[[f64; D]; 2]) -> Result<Bounds<D>, FormulaError> {
        self.work += steps.places();
        let mut bounds = self.pass.run(steps, cell)?;
        let is_known = bounds.value.low >= 0.0 || bounds.value.high < 0.0;
        if !is_known && bounds.slopes.iter().all(|slope| slope.is_finite()) {
            bounds.value = self.better_value(steps, cell, &bounds);
        }
        Ok(bounds)
    }

    fn better_value(
        &mut self,
        steps: &Steps,
        [low, high]: &[[f64; D]; 2],
        bounds: &Bounds<D>,
    ) -> Interval {
        self.work += steps.places();
        let middle: [f64; D] = std::array::from_fn(|i| low[i] + (high[i] - low[i]) / 2.0);
        let Ok(at_middle) = self.middle.run(steps, &[middle; 2]) else {
            return bounds.value;
        };
        // The exact values are in these bounds. With the error, the values
        // that an `f64` gives are in them too.
        let mut change = Interval::new(-bounds.error, bounds.error);
        for i in 0..D {
            let distance = Interval::new(low[i], high[i]).sub(Interval::point(middle[i]));
            change = change.add(bounds.slopes[i].mul(distance));
        }
        let value = at_middle.value.add(change);
        value.common(bounds.value).unwrap_or(bounds.value)
    }
}
