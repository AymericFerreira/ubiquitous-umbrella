//! Fits polynomials to the values of all the sets but one.

use rayon::prelude::*;

use super::{basis::Basis, dot};

/// Only this many points of each set are used to choose a polynomial. More
/// would take long, and would not make it much better.
const MOST_POINTS: usize = 1024;
/// Keeps the equations solvable, as a share of the number of points.
const SMALL: f64 = 1e-13;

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

/// The polynomials for all the sets.
#[derive(Default)]
pub(crate) struct Polynomials {
    /// The factors for each set, from the values of the other sets.
    pub(crate) factors: Vec<Vec<f64>>,
    /// The mean over the shape of the square of what they leave, about.
    pub(crate) left: f64,
}

/// For each set, finds the best polynomial for all the other sets. All the sets
/// use the same degree: the one that leaves the least.
///
/// What is left has two parts. One is seen at the points that the polynomials
/// did not use. The other is how much the polynomials differ from each other
/// over the whole shape. In a corner where no point fell, they can be far from
/// the function. The first part does not see this, but the second one does.
pub(crate) fn fit_others(fits: &[Fit], by_degree: &[usize]) -> Polynomials {
    let candidates: Vec<Vec<(f64, Vec<f64>)>> = (0..fits.len())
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
            for (i, row) in matrix.iter_mut().enumerate() {
                row[i] += SMALL * points as f64;
            }
            let solved = cholesky(&mut matrix);
            forward(&matrix[..solved], &mut right);
            // The first rows are also the solution for a smaller degree.
            by_degree
                .iter()
                .map(|terms| {
                    let factors = backward(&matrix, &right[..(*terms).min(solved)]);
                    (fits[set].squares_left(&factors), factors)
                })
                .collect()
        })
        .collect();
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

/// Splits a symmetric matrix into a triangle times itself, in place. Returns
/// how many rows could be done.
fn cholesky(matrix: &mut [Vec<f64>]) -> usize {
    for i in 0..matrix.len() {
        let (before, rest) = matrix.split_at_mut(i);
        let row = &mut rest[0];
        for (j, other) in before.iter().enumerate() {
            row[j] = (row[j] - dot(&row[..j], &other[..j])) / other[j];
        }
        let left = row[i] - dot(&row[..i], &row[..i]);
        if left.is_nan() || left <= 0.0 {
            return i;
        }
        row[i] = left.sqrt();
    }
    matrix.len()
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
