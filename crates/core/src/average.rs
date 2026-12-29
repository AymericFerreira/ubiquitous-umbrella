//! The average of a function over a shape, from few evaluations.
//!
//! 1. The function is evaluated at some independent sets of even points.
//! 2. For each set, a polynomial is fitted to the values of the *other* sets.
//!    Its own average over the shape is known from many free points: they cost
//!    no evaluation.
//! 3. The answer of a set is the average of the polynomial, plus the mean of
//!    what is left, function minus polynomial, at the points of the set.
//!
//! The polynomial of a set never saw its points. So the answer of each set is
//! right on average, even when the polynomial is a bad copy of the function.
//! A good copy only makes what is left small. The answers differ by chance, and
//! their spread gives the error bar.
//!
//! The free points are different for each set too. So the spread also shows
//! their error.

use std::fmt;

use rayon::prelude::*;

use crate::{Part, Shape, ShapeError, Uniform};

mod basis;
mod fit;

use basis::Basis;
use fit::{Fit, Polynomials};

/// The number of independent sets of points.
const SETS: usize = 8;
/// The points of each set in the first round.
const FIRST: usize = 32;
/// The free points of each set, in the first round and at most.
const FREE: usize = 1 << 14;
const MOST_FREE: usize = 1 << 21;
/// More free points than this are made in parts, to use less memory.
const FREE_PART: usize = 1 << 19;
/// A polynomial is fitted to at least this many values for each of its terms.
const VALUES_PER_TERM: usize = 2;
/// The bar joins four errors. These numbers were chosen from many functions
/// with a known average. See `Search::answers`.
///
/// The first one is this many times the standard error of the mean of the sets.
/// For sets with a normal spread, 3.5 alone would hold in 99 % of the cases. But
/// the means of even points have rare large errors, and the search stops at a
/// round that looks good.
const SPREAD: f64 = 6.0;
/// The second one is this many times the error that random points would have for
/// what the polynomials leave. All the sets can miss the same small corner, and
/// then they agree on a wrong answer.
const LEFT: f64 = 3.0;
/// With more evaluations than this, there are fewer and fewer such corners.
const FEW: f64 = 1024.0;
/// The third one is the weight of this many of the free points of a set. When a
/// shape has several parts, the number of points in each part is a whole number.
const FREE_STEP: f64 = 2.0;
/// The fourth one is for a part of the shape without points, such as the thin
/// side of a sheet. There, the function can be this many times its usual spread
/// away from the polynomial.
const UNSEEN: f64 = 2.0;
/// The functions of the basis up to this degree tell which parts have no points.
/// This is enough to tell apart the sides of a box.
const LOW_DEGREE: usize = 4;
/// The points to make a basis. Some of them must be on the thin sides.
const BASIS_POINTS: usize = 2048;
/// A stream of the seed that nothing else uses.
const STREAM: u64 = 3 << 61;

/// What [`average`] must reach, and what it can use.
///
/// ```
/// use ubiquitous_umbrella::Goal;
///
/// let goal = Goal { relative: 1e-4, ..Goal::default() };
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Goal {
    /// The largest error, as a share of the answer. 0.001 is 0.1 %.
    pub relative: f64,
    /// The largest error, in the unit of the answer. It is enough to reach one
    /// of the two. Use it when the answer can be close to 0.
    pub absolute: f64,
    /// The size of the smallest detail of the function, as a share of the
    /// shape. The search uses enough points to hit such a detail in 99 % of
    /// the cases. 1 means that there is none.
    pub smallest_detail: f64,
    /// The search stops before it needs more evaluations than this.
    pub most_evaluations: usize,
    /// Another seed uses other points.
    pub seed: u64,
}

impl Default for Goal {
    fn default() -> Self {
        Self {
            relative: 1e-3,
            absolute: 0.0,
            smallest_detail: 1.0,
            most_evaluations: 1 << 20,
            seed: 0,
        }
    }
}

/// The answer of [`average`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Average {
    /// The average of the function over the shape.
    pub value: f64,
    /// The error bar. The exact average is between `value - error` and
    /// `value + error` in about 99 % of the cases.
    pub error: f64,
    /// How many times the function was evaluated.
    pub evaluations: usize,
    /// Tells if the error bar is as small as the goal, and if there were enough
    /// evaluations for the smallest detail.
    ///
    /// If not, there are two possible reasons. The search was not allowed more
    /// evaluations, or more of them would not help: then the error comes from
    /// the free points, and there are no more of these.
    pub reached: bool,
    /// A detail that takes a smaller share of the shape than this could be
    /// missed, and the error bar does not know about it.
    pub smallest_detail: f64,
}

/// The reason why there is no average.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum AverageError {
    /// The shape has no interior.
    NoInterior(ShapeError),
    /// A number of the goal is not possible. The text tells which one.
    InvalidGoal(&'static str),
    /// The function gave a value that is infinite or not a number.
    NotFinite,
    /// The function did not give one value for each point.
    WrongCount {
        /// The number of points.
        points: usize,
        /// The number of values.
        values: usize,
    },
}

impl fmt::Display for AverageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoInterior(error) => error.fmt(f),
            Self::InvalidGoal(reason) => f.write_str(reason),
            Self::NotFinite => {
                f.write_str("the function gave a value that is infinite or not a number")
            }
            Self::WrongCount { points, values } => write!(
                f,
                "the function must give one value for each point: it got {points} points, and \
                 gave {values} values"
            ),
        }
    }
}

impl std::error::Error for AverageError {}

/// Returns the average of a function over a shape.
///
/// It chooses the number of points by itself. A smooth function often needs
/// only 256. The function is called from many threads at once.
///
/// ```
/// use ubiquitous_umbrella::{average, Goal, Part, Sphere};
///
/// // The mean of x² in a ball of radius 1 is 1/5.
/// let ball = Sphere::new(1.0, [0.0; 3])?;
/// let answer = average(&ball, Part::Interior, &Goal::default(), |[x, _, _]| x * x)?;
/// assert!((answer.value - 0.2).abs() <= answer.error);
/// assert!(answer.reached && answer.error <= 0.001 * 0.2);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn average<const D: usize>(
    shape: &(impl Shape<D> + ?Sized),
    part: Part,
    goal: &Goal,
    function: impl Fn([f64; D]) -> f64 + Sync,
) -> Result<Average, AverageError> {
    average_many(shape, part, goal, |points| {
        Ok(points.par_iter().map(|p| function(*p)).collect())
    })
}

/// Like [`average`], for a function that takes many points at once, and that
/// can fail. It must give one value for each point.
///
/// There are only a few calls: one for each round, and each round doubles the
/// number of points.
pub fn average_many<const D: usize, E: From<AverageError>>(
    shape: &(impl Shape<D> + ?Sized),
    part: Part,
    goal: &Goal,
    mut function: impl FnMut(&[[f64; D]]) -> Result<Vec<f64>, E>,
) -> Result<Average, E> {
    let fewest = check(goal)?;
    let mut search = Search::new(shape, part, goal.seed)?;
    let mut free = FREE;
    loop {
        search.evaluate(&mut function)?;
        let evaluations = SETS * search.count;
        let (value, error, is_free) = loop {
            let Answers {
                value,
                error,
                free_error,
            } = search.answers(free);
            let target = goal.absolute.max(goal.relative * value.abs());
            // Half of the error, or more, can come from the free points. More
            // evaluations do not help then. More free points do.
            let is_free = free_error > error / 2.0;
            if error <= target || !is_free || free >= MOST_FREE {
                break (value, error, is_free);
            }
            free *= 4;
        };
        let is_enough = evaluations >= fewest;
        let is_precise = error <= goal.absolute.max(goal.relative * value.abs());
        let reached = is_enough && is_precise;
        let is_done = is_enough && (is_precise || is_free);
        if is_done || 2 * evaluations > goal.most_evaluations {
            return Ok(Average {
                value,
                error,
                evaluations,
                reached,
                smallest_detail: missed_share(evaluations),
            });
        }
        search.count *= 2;
    }
}

/// Returns the fewest evaluations for the smallest detail.
fn check(goal: &Goal) -> Result<usize, AverageError> {
    let errors = [goal.relative, goal.absolute];
    let detail = goal.smallest_detail;
    let reason = if errors.iter().any(|e| !e.is_finite() || *e < 0.0) {
        "the errors must be finite, and 0 or more"
    } else if errors == [0.0; 2] {
        "one of the two errors must be more than 0"
    } else if !(detail > 0.0 && detail <= 1.0) {
        "the smallest detail must be more than 0, and at most 1"
    } else if goal.most_evaluations < SETS * FIRST {
        "the most evaluations must be 256 or more"
    } else {
        return Ok((MISS / detail).ceil() as usize);
    };
    Err(AverageError::InvalidGoal(reason))
}

/// The logarithm of 100: n points all miss a share s of the shape with a chance
/// of about exp(-n s), and this must be 1 %.
const MISS: f64 = 4.605_170_185_988_092;

fn missed_share(evaluations: usize) -> f64 {
    MISS / evaluations as f64
}

struct Search<'a, const D: usize, S: ?Sized> {
    shape: &'a S,
    part: Part,
    /// The seeds of the points of each set, and of its free points.
    seeds: [[u64; 2]; SETS],
    basis_seed: u64,
    /// The points of each set that are wanted now.
    count: usize,
    points: [Vec<[f64; D]>; SETS],
    values: [Vec<f64>; SETS],
    basis: Option<Basis<D>>,
    fits: Vec<Fit>,
    /// The polynomial for each set. They are empty when they must be computed
    /// again.
    polynomials: Polynomials,
    /// The averages of the functions of the basis, for each set, and from how
    /// many free points.
    means: (usize, Vec<Vec<f64>>),
}

struct Answers {
    value: f64,
    /// The error bar, and the part of it that comes from the free points.
    error: f64,
    free_error: f64,
}

impl<'a, const D: usize, S: Shape<D> + ?Sized> Search<'a, D, S> {
    fn new(shape: &'a S, part: Part, seed: u64) -> Result<Self, AverageError> {
        if matches!(part, Part::Interior) {
            shape.check_interior().map_err(AverageError::NoInterior)?;
        }
        let mut random = Uniform::new(seed, STREAM);
        Ok(Self {
            shape,
            part,
            seeds: std::array::from_fn(|_| [random.bits(), random.bits()]),
            basis_seed: random.bits(),
            count: FIRST,
            points: std::array::from_fn(|_| Vec::new()),
            values: std::array::from_fn(|_| Vec::new()),
            basis: None,
            fits: Vec::new(),
            polynomials: Polynomials::default(),
            means: (0, Vec::new()),
        })
    }

    fn sample(&self, n: usize, seed: u64) -> Vec<[f64; D]> {
        match self.part {
            Part::Interior => self.shape.sample_interior_even(n, seed),
            Part::Surface => self.shape.sample_surface_even(n, seed),
        }
    }

    /// Evaluates the function at the new points, and adds them to the fits.
    fn evaluate<E: From<AverageError>>(
        &mut self,
        function: &mut impl FnMut(&[[f64; D]]) -> Result<Vec<f64>, E>,
    ) -> Result<(), E> {
        let old = self.points[0].len();
        let sets: Vec<_> = self
            .seeds
            .par_iter()
            .map(|[seed, _]| self.sample(self.count, *seed))
            .collect();
        let new: Vec<_> = sets.iter().flat_map(|set| &set[old..]).copied().collect();
        let values = function(&new)?;
        if values.len() != new.len() {
            let (points, values) = (new.len(), values.len());
            return Err(AverageError::WrongCount { points, values }.into());
        }
        if values.iter().any(|v| !v.is_finite()) {
            return Err(AverageError::NotFinite.into());
        }
        for (set, new) in self.values.iter_mut().zip(values.chunks(self.count - old)) {
            set.extend_from_slice(new);
        }
        for (set, new) in self.points.iter_mut().zip(sets) {
            *set = new;
        }

        // With more values, a polynomial can have more terms.
        let terms = (SETS - 1) * self.count / VALUES_PER_TERM;
        let degree = basis::largest_degree::<D>(terms);
        let mut first = old;
        if self.basis.as_ref().is_none_or(|b| b.degree() < degree) {
            // These free points are used for nothing else. So the averages
            // of the basis stay independent of the basis.
            let points = self.sample(BASIS_POINTS, self.basis_seed);
            let basis = Basis::new(&points, degree);
            self.fits = vec![Fit::new(basis.len()); SETS];
            self.basis = Some(basis);
            self.means = (0, Vec::new());
            first = 0;
        }
        if first == 0 || self.fits.iter().any(Fit::wants_more) {
            self.polynomials.factors.clear();
        }
        if let Some(basis) = &self.basis {
            let sets = self.points.par_iter().zip(&self.values);
            self.fits
                .par_iter_mut()
                .zip(sets)
                .for_each(|(fit, (points, values))| {
                    fit.add(basis, &points[first..], &values[first..]);
                });
        }
        Ok(())
    }

    fn answers(&mut self, free: usize) -> Answers {
        let Some(basis) = &self.basis else {
            unreachable!("the basis comes with the first values");
        };
        if self.means.0 != free {
            let means = self.seeds.par_iter().map(|[_, seed]| {
                let mut sums = vec![0.0; basis.len()];
                for part in 0..free.div_ceil(FREE_PART) {
                    let seed = Uniform::new(*seed, STREAM + part as u64).bits();
                    let more = basis.sums(&self.sample(free.min(FREE_PART), seed));
                    sums.iter_mut().zip(more).for_each(|(s, v)| *s += v);
                }
                sums.iter_mut().for_each(|s| *s /= free as f64);
                sums
            });
            self.means = (free, means.collect());
        }
        let means = &self.means.1;
        if self.polynomials.factors.is_empty() {
            self.polynomials = fit::fit_others(&self.fits, basis.terms_by_degree());
        }
        let Polynomials {
            factors: fitted,
            left,
            is_seen,
        } = &self.polynomials;
        let answer = |set: usize| {
            let (fit, factors) = (&self.fits[set], &fitted[set]);
            fit.mean_left(factors) + dot(factors, &means[set])
        };
        let answers: Vec<_> = (0..SETS).map(answer).collect();
        let free_part = |set: usize| dot(&fitted[0], &means[set]);
        let free_parts: Vec<_> = (0..SETS).map(free_part).collect();
        let (value, spread) = mean_and_error(&answers);
        let evaluations = self.fits.iter().map(Fit::points).sum::<usize>() as f64;
        let as_random = (left / evaluations * (FEW / evaluations).min(1.0)).sqrt();
        let unseen = UNSEEN * self.unseen(basis, is_seen);
        // The first function of the basis is constant. The squares of the other
        // factors give how much the polynomial changes over the shape.
        let changes = fitted[0].iter().skip(1).map(|f| f * f).sum::<f64>().sqrt();
        let free_step = FREE_STEP * changes / free as f64;
        Answers {
            value,
            error: (SPREAD * spread)
                .hypot(LEFT * as_random)
                .hypot(unseen)
                .hypot(free_step),
            free_error: (SPREAD * mean_and_error(&free_parts).1).hypot(free_step),
        }
    }

    /// The error from the parts of the shape without points, if the function is
    /// away from the polynomial there by its usual spread.
    ///
    /// The mean of each function of the basis is 0 over the shape. Over the
    /// points it is not, and this tells how much a part is missing.
    fn unseen(&self, basis: &Basis<D>, is_seen: &[bool]) -> f64 {
        let low = basis.terms_by_degree()[LOW_DEGREE.min(basis.degree())];
        let points: usize = self.fits.iter().map(Fit::points).sum();
        let squares: f64 = (0..low)
            .filter(|term| !is_seen[*term])
            .map(|term| {
                let sum: f64 = self.fits.iter().map(|fit| fit.sums()[term]).sum();
                let mean = sum / points as f64;
                mean * mean * basis.shares()[term]
            })
            .sum();
        let means = self.fits.iter().map(Fit::means);
        let [mean, square] = means.fold([0.0; 2], |[a, b], [mean, square]| {
            [a + mean / SETS as f64, b + square / SETS as f64]
        });
        (squares * (square - mean * mean).max(0.0)).sqrt()
    }
}

/// The sum of the products. It makes 8 sums side by side, because a processor
/// can do them at once.
fn dot(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len().min(b.len());
    let (a, a_rest) = a[..n].as_chunks::<8>();
    let (b, b_rest) = b[..n].as_chunks::<8>();
    let mut sums = [0.0; 8];
    for (a, b) in a.iter().zip(b) {
        for i in 0..8 {
            sums[i] += a[i] * b[i];
        }
    }
    let rest: f64 = a_rest.iter().zip(b_rest).map(|(a, b)| a * b).sum();
    sums.iter().sum::<f64>() + rest
}

/// The mean of independent values, and its standard error.
fn mean_and_error(values: &[f64]) -> (f64, f64) {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let squares: f64 = values.iter().map(|v| (v - mean) * (v - mean)).sum();
    (mean, (squares / (n * (n - 1.0))).sqrt())
}
