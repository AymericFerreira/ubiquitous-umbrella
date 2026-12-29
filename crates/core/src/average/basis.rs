//! Polynomials that are independent of each other on a shape.

use rayon::prelude::*;

use super::dot;

/// The most terms of a polynomial.
pub(crate) const MOST_TERMS: usize = 455;
/// A term is left out when the others already give all but this share of it. On
/// a sphere for example, x² + y² + z² is always 1.
const NOTHING_NEW: f64 = 1e-9;

/// This many points are done side by side.
const BLOCK: usize = 64;

/// The Legendre polynomial of degree k at x, from the two before it.
#[inline]
fn next_legendre(k: usize, x: f64, last: f64, older: f64) -> f64 {
    let k = k as f64;
    (2.0 * k - 1.0) / k * (x * last) - (k - 1.0) / k * older
}

/// The number of products of powers up to a degree, in D dimensions.
fn count<const D: usize>(degree: usize) -> usize {
    (1..=D).fold(1, |count, i| count * (degree + i) / i)
}

/// The largest degree with at most this many terms.
pub(crate) fn largest_degree<const D: usize>(terms: usize) -> usize {
    let most = terms.min(MOST_TERMS);
    (0..)
        .take_while(|d| count::<D>(*d) <= most)
        .last()
        .unwrap_or(0)
}

pub(crate) struct Basis<const D: usize> {
    /// The box around the shape goes from -1 to 1.
    middle: [f64; D],
    half: [f64; D],
    degree: usize,
    /// Each product takes one Legendre polynomial for each axis. They are in
    /// the order of their total degree.
    products: Vec<[usize; D]>,
    /// Each function of the basis is a sum of the products up to its own. The
    /// functions are at right angles to each other on the shape, about.
    functions: Vec<Vec<f64>>,
    /// For each degree, how many functions have at most this degree.
    by_degree: Vec<usize>,
    /// For each function, about which share of the shape it is large on. It is
    /// small for a function that only sees the thin side of a sheet.
    shares: Vec<f64>,
}

impl<const D: usize> Basis<D> {
    pub(crate) fn new(points: &[[f64; D]], degree: usize) -> Self {
        let bound = |start: f64, pick: fn(f64, f64) -> f64| -> [f64; D] {
            std::array::from_fn(|i| points.iter().map(|p| p[i]).fold(start, pick))
        };
        let (low, high) = (
            bound(f64::INFINITY, f64::min),
            bound(f64::NEG_INFINITY, f64::max),
        );
        let products = products::<D>(degree);
        let mut basis = Self {
            // Half of each number, because the size of a huge box can overflow.
            middle: std::array::from_fn(|i| low[i] / 2.0 + high[i] / 2.0),
            half: std::array::from_fn(|i| high[i] / 2.0 - low[i] / 2.0),
            degree,
            products,
            functions: Vec::new(),
            by_degree: Vec::new(),
            shares: Vec::new(),
        };
        basis.make_functions(points);
        basis
    }

    /// Gram and Schmidt: takes away from each product what the functions
    /// before it already give.
    fn make_functions(&mut self, points: &[[f64; D]]) {
        let n = points.len();
        let scale = 1.0 / (n as f64).sqrt();
        // One row for each product, with its values at all the points.
        let mut rows = vec![vec![0.0; n]; self.products.len()];
        let mut products = vec![0.0; self.products.len()];
        for (i, p) in points.iter().enumerate() {
            self.products_at(*p, &mut products);
            for (row, value) in rows.iter_mut().zip(&products) {
                row[i] = value * scale;
            }
        }
        let mut done: Vec<Vec<f64>> = Vec::new();
        let mut next = 0;
        for degree in 0..=self.degree {
            while next < self.products.len() && self.products[next].iter().sum::<usize>() == degree
            {
                let mut row = std::mem::take(&mut rows[next]);
                let mut function = vec![0.0; next + 1];
                function[next] = 1.0;
                let size = dot(&row, &row);
                // Two rounds: the second one takes away the rounding errors.
                for _ in 0..2 {
                    let shares: Vec<_> = done.par_iter().map(|other| dot(&row, other)).collect();
                    for ((share, other), old) in shares.iter().zip(&done).zip(&self.functions) {
                        row.iter_mut().zip(other).for_each(|(v, o)| *v -= share * o);
                        function
                            .iter_mut()
                            .zip(old)
                            .for_each(|(v, o)| *v -= share * o);
                    }
                }
                let left = dot(&row, &row);
                if left > NOTHING_NEW * size {
                    let factor = 1.0 / left.sqrt();
                    row.iter_mut().for_each(|v| *v *= factor);
                    function.iter_mut().for_each(|v| *v *= factor);
                    // The mean of the square is 1. If the function is large on a
                    // share s only, its square is 1/s there, and the mean of
                    // the square of that is 1/s too.
                    let fourth: f64 = row.iter().map(|v| v.powi(4)).sum();
                    self.shares.push(1.0 / (n as f64 * fourth));
                    done.push(row);
                    self.functions.push(function);
                }
                next += 1;
            }
            self.by_degree.push(self.functions.len());
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.functions.len()
    }

    pub(crate) fn degree(&self) -> usize {
        self.degree
    }

    pub(crate) fn terms_by_degree(&self) -> &[usize] {
        &self.by_degree
    }

    /// Where a point is along an axis, from -1 to 1 in the box.
    #[inline]
    fn place(&self, p: [f64; D], axis: usize) -> f64 {
        // Without a width, all the points are in the middle.
        if self.half[axis] > 0.0 {
            (p[axis] - self.middle[axis]) / self.half[axis]
        } else {
            0.0
        }
    }

    pub(crate) fn shares(&self) -> &[f64] {
        &self.shares
    }

    #[inline]
    fn products_at(&self, p: [f64; D], out: &mut [f64]) {
        const MOST: usize = 64;
        let mut tables = [[1.0; MOST]; D];
        for (axis, table) in tables.iter_mut().enumerate() {
            table[1] = self.place(p, axis);
            for k in 2..=self.degree {
                table[k] = next_legendre(k, table[1], table[k - 1], table[k - 2]);
            }
        }
        for (value, product) in out.iter_mut().zip(&self.products) {
            *value = (0..D).map(|axis| tables[axis][product[axis]]).product();
        }
    }

    /// The values of all the functions, from the values of the products.
    #[inline]
    fn combine(&self, products: &[f64]) -> Vec<f64> {
        self.functions.iter().map(|f| dot(f, products)).collect()
    }

    /// Calls `use_values` with the values of all the functions at each point.
    pub(crate) fn for_each(&self, points: &[[f64; D]], mut use_values: impl FnMut(usize, &[f64])) {
        let mut products = vec![0.0; self.products.len()];
        for (i, p) in points.iter().enumerate() {
            self.products_at(*p, &mut products);
            use_values(i, &self.combine(&products));
        }
    }

    /// The sum of each function over points.
    pub(crate) fn sums(&self, points: &[[f64; D]]) -> Vec<f64> {
        let sums = |chunk: &[[f64; D]]| {
            let mut sums = vec![0.0; self.products.len()];
            let mut tables = vec![[[1.0; BLOCK]; D]; self.degree.max(1) + 1];
            for block in chunk.chunks(BLOCK) {
                self.add_block(block, &mut tables, &mut sums);
            }
            sums
        };
        // The sums must not depend on the threads, so add them in order.
        let parts: Vec<_> = points.par_chunks(64 * BLOCK).map(sums).collect();
        let mut total = vec![0.0; self.products.len()];
        for part in parts {
            total.iter_mut().zip(part).for_each(|(s, v)| *s += v);
        }
        self.combine(&total)
    }

    /// Adds the products at a few points. This is `products_at` for many points
    /// side by side, and it is about 10 times faster.
    fn add_block(&self, block: &[[f64; D]], tables: &mut [[[f64; BLOCK]; D]], sums: &mut [f64]) {
        for axis in 0..D {
            for (x, p) in tables[1][axis].iter_mut().zip(block) {
                *x = self.place(*p, axis);
            }
            for k in 2..=self.degree {
                let (before, rest) = tables.split_at_mut(k);
                let (x, last) = (&before[1][axis], &before[k - 1][axis]);
                let (older, new) = (&before[k - 2][axis], &mut rest[0][axis]);
                for i in 0..BLOCK {
                    new[i] = next_legendre(k, x[i], last[i], older[i]);
                }
            }
        }
        for (sum, product) in sums.iter_mut().zip(&self.products) {
            let mut values = tables[product[0]][0];
            for axis in 1..D {
                let factors = &tables[product[axis]][axis];
                values.iter_mut().zip(factors).for_each(|(v, f)| *v *= f);
            }
            *sum += dot(&values[..block.len()], &[1.0; BLOCK]);
        }
    }
}

/// All the products of powers up to a total degree, in the order of this
/// degree.
fn products<const D: usize>(degree: usize) -> Vec<[usize; D]> {
    let mut all = vec![[0; D]];
    for axis in 0..D {
        all = all
            .iter()
            .flat_map(|product| {
                let left = degree - product.iter().sum::<usize>();
                (0..=left).map(move |power| {
                    let mut product = *product;
                    product[axis] = power;
                    product
                })
            })
            .collect();
    }
    all.sort_by_key(|product| product.iter().sum::<usize>());
    all
}
