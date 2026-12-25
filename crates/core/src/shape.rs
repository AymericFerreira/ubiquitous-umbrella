use std::fmt;

use rayon::prelude::*;

use crate::Uniform;

/// Points per block. Each block has its own random stream, so the number of
/// threads never changes the result. Changing this value changes the points
/// that a seed gives. Up to this many points, no other thread is used.
pub const BLOCK: usize = 16_384;

/// Keeps surface streams apart from interior streams. Without it, the same
/// seed would give related points inside and on the surface.
const SURFACE_STREAMS: u64 = 1 << 63;

/// A shape in `D` dimensions that can give uniform random points.
///
/// When a direct formula exists, a point function should always use the same
/// number of random numbers. Then the numbers of point `i` are at a known
/// place, and a GPU can compute each point alone.
pub trait Shape<const D: usize>: Sync {
    /// Returns one uniform point inside the shape.
    fn interior_point(&self, random: &mut Uniform) -> [f64; D];

    /// Returns one uniform point on the boundary of the shape.
    /// In 2D, the boundary is the outline.
    fn surface_point(&self, random: &mut Uniform) -> [f64; D];

    /// Fills `out` with uniform points inside the shape.
    fn fill_interior(&self, out: &mut [[f64; D]], seed: u64) {
        fill(out, seed, 0, |random| self.interior_point(random));
    }

    /// Fills `out` with uniform points on the boundary of the shape.
    fn fill_surface(&self, out: &mut [[f64; D]], seed: u64) {
        fill(out, seed, SURFACE_STREAMS, |random| {
            self.surface_point(random)
        });
    }

    /// Same points as [`Shape::fill_interior`], stored column by column: first
    /// all the x, then all the y, and so on. R and MATLAB store tables this way.
    ///
    /// # Panics
    ///
    /// Panics if the length of `out` is not a multiple of `D`.
    fn fill_interior_columns(&self, out: &mut [f64], seed: u64) {
        fill_columns(out, seed, 0, |random| self.interior_point(random));
    }

    /// Same points as [`Shape::fill_surface`], stored column by column.
    ///
    /// # Panics
    ///
    /// Panics if the length of `out` is not a multiple of `D`.
    fn fill_surface_columns(&self, out: &mut [f64], seed: u64) {
        fill_columns(out, seed, SURFACE_STREAMS, |random| {
            self.surface_point(random)
        });
    }

    /// Returns `n` uniform points inside the shape.
    fn sample_interior(&self, n: usize, seed: u64) -> Vec<[f64; D]> {
        let mut out = vec![[0.0; D]; n];
        self.fill_interior(&mut out, seed);
        out
    }

    /// Returns `n` uniform points on the boundary of the shape.
    fn sample_surface(&self, n: usize, seed: u64) -> Vec<[f64; D]> {
        let mut out = vec![[0.0; D]; n];
        self.fill_surface(&mut out, seed);
        out
    }
}

fn fill<const D: usize>(
    out: &mut [[f64; D]],
    seed: u64,
    first_stream: u64,
    point: impl Fn(&mut Uniform) -> [f64; D] + Sync,
) {
    let fill_block = |(index, block): (usize, &mut [[f64; D]])| {
        let mut random = Uniform::new(seed, first_stream + index as u64);
        for p in block {
            *p = point(&mut random);
        }
    };
    if out.len() <= BLOCK {
        // One block: waking up other threads would only cost time.
        fill_block((0, out));
    } else {
        out.par_chunks_mut(BLOCK).enumerate().for_each(fill_block);
    }
}

fn fill_columns<const D: usize>(
    out: &mut [f64],
    seed: u64,
    first_stream: u64,
    point: impl Fn(&mut Uniform) -> [f64; D] + Sync,
) {
    assert!(
        out.len().is_multiple_of(D),
        "the length must be a multiple of {D}"
    );
    let n = out.len() / D;
    if n == 0 {
        return;
    }
    // Block i has one part in each column.
    let mut columns = out.chunks_mut(n).map(|column| column.chunks_mut(BLOCK));
    let mut columns: [_; D] = std::array::from_fn(|_| columns.next().unwrap());
    let mut blocks: Vec<[&mut [f64]; D]> = (0..n.div_ceil(BLOCK))
        .map(|_| std::array::from_fn(|axis| columns[axis].next().unwrap()))
        .collect();
    let fill_block = |(index, block): (usize, &mut [&mut [f64]; D])| {
        let mut random = Uniform::new(seed, first_stream + index as u64);
        for i in 0..block[0].len() {
            let p = point(&mut random);
            for (column, value) in block.iter_mut().zip(p) {
                column[i] = value;
            }
        }
    };
    if blocks.len() == 1 {
        fill_block((0, &mut blocks[0]));
    } else {
        blocks.par_iter_mut().enumerate().for_each(fill_block);
    }
}

/// The reason why a shape could not be created.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ShapeError {
    /// The radius is zero, negative, infinite or not a number.
    InvalidRadius,
    /// A radius is zero, negative, infinite or not a number.
    InvalidRadii,
    /// The minor radius of a torus is larger than its major radius.
    MinorRadiusTooLarge,
    /// The height is zero, negative, infinite or not a number.
    InvalidHeight,
    /// A size is zero, negative, infinite or not a number.
    InvalidSize,
    /// A coordinate of the center is infinite or not a number.
    InvalidCenter,
    /// A coordinate of a vertex is infinite or not a number.
    InvalidVertex,
    /// The 3 vertices of a triangle are on one line.
    FlatTriangle,
    /// The 4 vertices of a tetrahedron are in one plane.
    FlatTetrahedron,
    /// A polygon has fewer than 3 vertices.
    TooFewVertices,
    /// The area of a polygon is zero: its vertices are on one line.
    FlatPolygon,
    /// The outline of a polygon crosses or touches itself, or repeats a
    /// vertex.
    SelfIntersectingPolygon,
}

impl fmt::Display for ShapeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidRadius => "radius must be a finite number greater than 0",
            Self::InvalidRadii => "radii must contain only finite numbers greater than 0",
            Self::MinorRadiusTooLarge => {
                "the minor radius of a torus must not be larger than its major radius"
            }
            Self::InvalidHeight => "height must be a finite number greater than 0",
            Self::InvalidSize => "size must contain only finite numbers greater than 0",
            Self::InvalidCenter => "center must contain only finite numbers",
            Self::InvalidVertex => "vertices must contain only finite numbers",
            Self::FlatTriangle => "the 3 vertices of a triangle must not be on one line",
            Self::FlatTetrahedron => "the 4 vertices of a tetrahedron must not be in one plane",
            Self::TooFewVertices => "a polygon must have at least 3 vertices",
            Self::FlatPolygon => {
                "the area of a polygon must not be zero: its vertices are on one line"
            }
            Self::SelfIntersectingPolygon => {
                "the outline of a polygon must not cross or touch itself, or repeat a vertex"
            }
        })
    }
}

impl std::error::Error for ShapeError {}

fn is_length(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

pub(crate) fn check_size(size: &[f64]) -> Result<(), ShapeError> {
    if size.iter().all(|s| is_length(*s)) {
        Ok(())
    } else {
        Err(ShapeError::InvalidSize)
    }
}

pub(crate) fn check_radius(radius: f64) -> Result<(), ShapeError> {
    if is_length(radius) {
        Ok(())
    } else {
        Err(ShapeError::InvalidRadius)
    }
}

pub(crate) fn check_radii(radii: &[f64]) -> Result<(), ShapeError> {
    if radii.iter().all(|r| is_length(*r)) {
        Ok(())
    } else {
        Err(ShapeError::InvalidRadii)
    }
}

pub(crate) fn check_height(height: f64) -> Result<(), ShapeError> {
    if is_length(height) {
        Ok(())
    } else {
        Err(ShapeError::InvalidHeight)
    }
}

pub(crate) fn check_center(center: &[f64]) -> Result<(), ShapeError> {
    if center.iter().all(|c| c.is_finite()) {
        Ok(())
    } else {
        Err(ShapeError::InvalidCenter)
    }
}

pub(crate) fn check_vertices<const D: usize>(vertices: &[[f64; D]]) -> Result<(), ShapeError> {
    if vertices.iter().flatten().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(ShapeError::InvalidVertex)
    }
}
