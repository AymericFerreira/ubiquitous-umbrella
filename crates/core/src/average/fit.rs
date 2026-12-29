//! Fits polynomials to the values of all the sets but one.

use rayon::prelude::*;

use super::{basis::Basis, dot};

/// Only this many points of each set are used to choose a polynomial. More
/// would take long, and would not make it much better.
const MOST_POINTS: usize = 1024;
/// The points show a function of the basis when the part of it that is new to
/// them is at least this share of what it is over the whole shape.
const SEEN: f64 = 0.1;

/// What must be known about the points and the values of a set.
#[derive(Clone)]
pub(crate) struct Fit {
    /// For the first points: the sums of the products of two functions, of a
    /// function and the value, and of the squares of the values.
    fitted: usize,
    pairs: Vec<Vec<f64>>,
    with_value: Vec<f64>,
    squares: f64,
    /// For all the points: the sums of the functions and of the values.
    points: usize,
    sums: Vec<f64>,
    values: f64,
}

impl Fit {
    pub(crate) fn new(terms: usize) -> Self {
        Self {
            fitted: 0,
            pairs: (0..terms).map(|i| vec![0.0; i + 1]).collect(),
            with_value: vec![0.0; terms],
            squares: 0.0,
            points: 0,
            sums: vec![0.0; terms],
            values: 0.0,
        }
    }

    pub(crate) fn points(&self) -> usize {
        self.points
    }

    /// Tells if more points can still change the polynomials.
    pub(crate) fn wants_more(&self) -> bool {
        self.fitted < MOST_POINTS
    }

    pub(crate) fn add<const D: usize>(
        &mut self,
        basis: &Basis<D>,
        points: &[[f64; D]],
        values: &[f64],
    ) {
        let used = points.len().min(MOST_POINTS - self.fitted);
        basis.for_each(&points[..used], |i, functions| {
            for (row, f) in self.pairs.iter_mut().zip(functions) {
                row.iter_mut().zip(functions).for_each(|(s, g)| *s += f * g);
            }
            let value = values[i];
            self.with_value
                .iter_mut()
                .zip(functions)
                .for_each(|(s, f)| *s += f * value);
            self.squares += value * value;
        });
        self.fitted += used;
        self.points += points.len();
        let sums = basis.sums(points);
        self.sums.iter_mut().zip(sums).for_each(|(s, v)| *s += v);
        self.values += values.iter().sum::<f64>();
    }

    /// The sums of the functions of the basis over all the points.
    pub(crate) fn sums(&self) -> &[f64] {
        &self.sums
    }

    /// The means of the values and of their squares, at the first points.
    pub(crate) fn means(&self) -> [f64; 2] {
        // The first function of the basis is always 1.
        [self.with_value[0], self.squares].map(|sum| sum / self.fitted as f64)
    }

    /// The mean of the function minus a polynomial, over all the points.
    pub(crate) fn mean_left(&self, factors: &[f64]) -> f64 {
        (self.values - dot(factors, &self.sums)) / self.points as f64
    }

    /// The sum of the squares of what a polynomial leaves, at the first points.
    fn squares_left(&self, factors: &[f64]) -> f64 {
        let mut pairs = 0.0;
        for (i, (row, f)) in self.pairs.iter().zip(factors).enumerate() {
            pairs += f * (2.0 * dot(&row[..i], factors) + f * row[i]);
        }
        self.squares - 2.0 * dot(factors, &self.with_value) + pairs
    }
}

/// For each degree, the sum of the squares of what the polynomial of a set
/// leaves, and its factors.
type Candidates = Vec<(f64, Vec<f64>)>;

/// The polynomials for all the sets.
#[derive(Default)]
pub(crate) struct Polynomials {
    /// The factors for each set, from the values of the other sets.
    pub(crate) factors: Vec<Vec<f64>>,
    /// The mean over the shape of the square of what they leave, about.
    pub(crate) left: f64,
    /// Tells which functions of the basis were used. The points do not show the
    /// other ones.
    pub(crate) is_seen: Vec<bool>,
}

/// For each set, finds the best polynomial for all the other sets. All the sets
/// use the same degree: the one that leaves the least.
///
/// What is left has two parts. One is seen at the points that the polynomials
/// did not use. The other is how much the polynomials differ from each other
/// over the whole shape. In a corner where no point fell, they can be far from
/// the function. The first part does not see this, but the second one does.
pub(crate) fn fit_others(fits: &[Fit], by_degree: &[usize]) -> Polynomials {
    let (candidates, seen): (Vec<Candidates>, Vec<Vec<bool>>) = (0..fits.len())
        .into_par_iter()
        .map(|set| {
            let others = || fits.iter().enumerate().filter(move |(i, _)| *i != set);
            let terms = fits[set].sums.len();
            let points: usize = others().map(|(_, fit)| fit.fitted).sum();
            let mut matrix: Vec<Vec<f64>> = (0..terms).map(|i| vec![0.0; i + 1]).collect();
            let mut right = vec![0.0; terms];
            for (_, fit) in others() {
                for (row, add) in matrix.iter_mut().zip(&fit.pairs) {
                    row.iter_mut().zip(add).for_each(|(s, v)| *s += v);
                }
                right
                    .iter_mut()
                    .zip(&fit.with_value)
                    .for_each(|(s, v)| *s += v);
            }
            let is_seen = cholesky(&mut matrix, SEEN * points as f64);
            for (value, _) in right.iter_mut().zip(&is_seen).filter(|(_, seen)| !**seen) {
                *value = 0.0;
            }
            forward(&matrix, &mut right);
            // The first rows are also the solution for a smaller degree.
            let candidates = by_degree
                .iter()
                .map(|terms| {
                    let factors = backward(&matrix, &right[..*terms]);
                    (fits[set].squares_left(&factors), factors)
                })
                .collect();
            (candidates, is_seen)
        })
        .unzip();
    let points: usize = fits.iter().map(|fit| fit.fitted).sum();
    let left = |degree: usize| {
        let squares: f64 = candidates.iter().map(|set| set[degree].0).sum();
        let factors: Vec<_> = candidates
            .iter()
            .map(|set| set[degree].1.as_slice())
            .collect();
        squares.max(0.0) / points as f64 + difference(&factors)
    };
    let (left, best) = (0..by_degree.len())
        .map(|degree| (left(degree), degree))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap_or_default();
    Polynomials {
        factors: candidates
            .into_iter()
            .map(|mut set| set.swap_remove(best).1)
            .collect(),
        left,
        is_seen: (0..seen[0].len())
            .map(|term| seen.iter().all(|set| set[term]))
            .collect(),
    }
}

/// How much the polynomials change by chance: the mean over the shape of the
/// square. Each one leaves out one set, so this is the jackknife.
///
/// The functions of the basis are at right angles, so the squares of the
/// factors can be added.
fn difference(polynomials: &[&[f64]]) -> f64 {
    let n = polynomials.len() as f64;
    let terms = polynomials.iter().map(|p| p.len()).min().unwrap_or(0);
    let squares: f64 = (0..terms)
        .map(|term| {
            let mean = polynomials.iter().map(|p| p[term]).sum::<f64>() / n;
            let square = |p: &&[f64]| (p[term] - mean) * (p[term] - mean);
            polynomials.iter().map(square).sum::<f64>()
        })
        .sum();
    squares * (n - 1.0) / n
}

/// Splits a symmetric matrix into a triangle times itself, in place. A row with
/// a smaller number than `least` left is not used: its factor will be 0.
///
/// Such a row is a function that the points do not show. On a thin sheet for
/// example, there can be no point on one of the thin sides. A factor for it would
/// only be a guess. Returns which rows are used.
fn cholesky(matrix: &mut [Vec<f64>], least: f64) -> Vec<bool> {
    let mut is_used = vec![true; matrix.len()];
    for i in 0..matrix.len() {
        let (before, rest) = matrix.split_at_mut(i);
        let row = &mut rest[0];
        for (j, other) in before.iter().enumerate() {
            row[j] = if is_used[j] {
                (row[j] - dot(&row[..j], &other[..j])) / other[j]
            } else {
                0.0
            };
        }
        let left = row[i] - dot(&row[..i], &row[..i]);
        is_used[i] = left > least;
        if is_used[i] {
            row[i] = left.sqrt();
        } else {
            row.fill(0.0);
            row[i] = 1.0;
        }
    }
    is_used
}

fn forward(triangle: &[Vec<f64>], right: &mut [f64]) {
    for (i, row) in triangle.iter().enumerate() {
        right[i] = (right[i] - dot(&row[..i], &right[..i])) / row[i];
    }
}

fn backward(triangle: &[Vec<f64>], right: &[f64]) -> Vec<f64> {
    let mut answer = right.to_vec();
    for i in (0..answer.len()).rev() {
        answer[i] /= triangle[i][i];
        let value = answer[i];
        answer[..i]
            .iter_mut()
            .zip(&triangle[i])
            .for_each(|(v, t)| *v -= value * t);
    }
    answer
}
