mod bounds;
mod cells;
mod error;
mod interval;
mod parse;
mod root;
mod steps;
mod surface;
#[cfg(test)]
mod tests;

use std::{fmt, sync::Arc};

use crate::{
    combined::{is_rare, try_until_found},
    even,
    region::{along, is_in_box},
    Region, Shape, Uniform,
};
use bounds::Judge;
use cells::{Cell, Cover, Effort, Forms, Picker};
pub use error::FormulaError;
use steps::Steps;
use surface::{Patch, Surface};

const INTERIOR: Effort = Effort {
    tested: 0.1,
    cells: 150_000,
    work: 40_000_000,
};
/// For each side of the box.
const CAP: Effort = Effort {
    tested: 0.02,
    cells: 10_000,
    work: 5_000_000,
};

/// The sides of the box must be between these two lengths. So no area or
/// volume is too large or too small for an `f64`.
const SMALLEST_SIDE: f64 = 1e-60;
const LARGEST_SIDE: f64 = 1e60;
/// The most sides of the box from 0 to the box. Rounding is then at most about
/// one millionth of a side.
const LARGEST_DISTANCE: f64 = (1u64 << 32) as f64;

/// A shape given by a formula, in 2D or in 3D.
///
/// The formula is a text with `x`, `y` and, in 3D, `z`. The interior is where
/// it is below 0, and only inside the box from `low` to `high`.
///
/// ```
/// use ubiquitous_umbrella::{Formula, Region, Shape};
///
/// let ball = Formula::new("x^2 + y^2 + z^2 - 1", [-2.0; 3], [2.0; 3])?;
/// let inside = ball.sample_interior(1000, 42);
/// let on_surface = ball.sample_surface(1000, 42);
/// assert!(ball.contains([0.5, 0.5, 0.5]));
/// let [low, high] = ball.interior_size_bounds();
/// assert!(low < 4.18879 && 4.18879 < high);
/// # Ok::<(), ubiquitous_umbrella::FormulaError>(())
/// ```
///
/// A formula can use:
///
/// - numbers like `2`, `0.5` and `1e-3`, and `pi`,
/// - `+`, `-`, `*`, `/`, and `^` with a whole number,
/// - `sqrt`, `abs`, `sin`, `cos`, and `min` and `max` with 2 values or more.
///
/// The angles are in radians. `max(a, b)` keeps the common part of two shapes,
/// `min(a, b)` joins them, and `max(a, -b)` removes the second one.
///
/// # The box
///
/// The box is a part of the shape. When the shape goes out of the box, it is
/// cut there. The flat cut is then a part of the surface, so the surface is
/// always closed around the interior.
///
/// # What is proven
///
/// The box is cut into cells, and bounds of the formula and of its slopes tell
/// what can be in each cell. These bounds are always right, also with
/// rounding. So no part of the shape can be missed because it is small or
/// thin.
///
/// - The points inside are uniform.
/// - The points on the surface are uniform, except in
///   [`Formula::unclear_cells`]. The surface has no points in these tiny
///   cells. They are around places where the surface has no clear direction:
///   the tip of a cone, or a line where the surface crosses itself. Most
///   formulas have none of them. Edges from `min`, `max` and `abs` are fine.
///
/// The surface in an unclear cell is not known, so its size is counted as the
/// size of all the sides of the cell. When this is more than 1/1000 of the
/// whole surface, the formula is refused. The size of the whole surface is an
/// estimate from random points, so this limit is not a proof. And a surface
/// that is folded many times inside such a tiny cell could have a larger size.
/// This is not checked.
///
/// "Uniform" is up to rounding. For example, a point can be about one rounding
/// error away from the surface.
#[derive(Clone)]
pub struct Formula<const D: usize> {
    text: Arc<str>,
    whole: Cell<D>,
    parts: Arc<Parts<D>>,
}

struct Parts<const D: usize> {
    /// The formula, and its short forms for some cells.
    forms: Vec<Steps>,
    interior: Cover<D>,
    caps: Vec<Cap<D>>,
    patches: Vec<Patch<D>>,
    /// Picks a cap or a patch: first all the caps, then all the patches.
    picker: Picker,
    surface_cover: f64,
    unclear: Vec<Cell<D>>,
}

/// The part of the shape on one side of the box.
struct Cap<const D: usize> {
    cover: Cover<D>,
    normal: [f64; D],
}

impl<const D: usize> Formula<D> {
    /// Creates a shape from a formula and the two corners of a box.
    ///
    /// This does all the work before the first point. It takes up to a few
    /// seconds for a shape with many thin parts.
    pub fn new(formula: &str, low: [f64; D], high: [f64; D]) -> Result<Self, FormulaError> {
        const { assert!(D == 2 || D == 3, "a formula is in 2D or in 3D") };
        let steps = parse::parse(formula, D)?;
        check_box(&low, &high)?;
        let whole = [low, high];
        let mut forms = Forms::new(steps);
        let mut judge = Judge::default();
        let interior = Cover::new(&whole, &mut forms, &mut judge, INTERIOR)?
            .ok_or(FormulaError::NothingInside)?;
        if is_rare(|random| interior.candidate(&forms.all, random).is_some()) {
            return Err(FormulaError::TooThin);
        }

        let mut caps = Vec::new();
        for axis in 0..D {
            for (side, sign) in [(low, -1.0), (high, 1.0)] {
                let mut flat = whole;
                flat[0][axis] = side[axis];
                flat[1][axis] = side[axis];
                if let Some(cover) = Cover::new(&flat, &mut forms, &mut judge, CAP)? {
                    let normal = along(axis, sign);
                    caps.push(Cap { cover, normal });
                }
            }
        }
        let mut sizes: Vec<f64> = caps.iter().map(|cap| cap.cover.size).collect();
        let least_of_caps: f64 = caps.iter().map(|cap| cap.cover.size_bounds[0]).sum();

        let surface = Surface::new(&whole, least_of_caps, &mut forms, &mut judge);
        let unclear_size: f64 = surface.unclear.iter().map(surface::size_of_sides).sum();
        if unclear_size > surface::MOST_UNCLEAR_SHARE * (least_of_caps + surface.estimate) {
            return Err(FormulaError::UnclearSurface {
                cells: surface.unclear.len(),
                size: surface::largest_side(&surface.unclear),
            });
        }
        sizes.extend(surface.patches.iter().map(Patch::cover));
        let parts = Parts {
            forms: forms.all,
            interior,
            caps,
            patches: surface.patches,
            surface_cover: sizes.iter().sum(),
            picker: Picker::new(sizes),
            unclear: surface.unclear,
        };
        if is_rare(|random| parts.surface_candidate(random).is_some()) {
            return Err(FormulaError::TooThin);
        }
        Ok(Self {
            text: formula.into(),
            whole,
            parts: Arc::new(parts),
        })
    }

    /// Returns the cells where the surface is not clear, as pairs of corners.
    ///
    /// They are tiny. The surface has no points in them. See
    /// [what is proven](Formula#what-is-proven).
    pub fn unclear_cells(&self) -> &[[[f64; D]; 2]] {
        &self.parts.unclear
    }
}

fn check_box(low: &[f64], high: &[f64]) -> Result<(), FormulaError> {
    let mut sides = low.iter().zip(high);
    let is_valid = |(low, high): (&f64, &f64)| low.is_finite() && high.is_finite() && low < high;
    if !sides.clone().all(is_valid) {
        return Err(FormulaError::InvalidBox);
    }
    let is_fine = |(low, high): (&f64, &f64)| {
        let size = high - low;
        let distance = low.abs().max(high.abs());
        (SMALLEST_SIDE..=LARGEST_SIDE).contains(&size) && distance <= size * LARGEST_DISTANCE
    };
    if sides.all(is_fine) {
        Ok(())
    } else {
        Err(FormulaError::BoxOutOfRange)
    }
}

impl<const D: usize> Parts<D> {
    #[inline]
    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; D], [f64; D])> {
        let part = self.picker.pick(random);
        match self.caps.get(part) {
            Some(cap) => {
                let p = cap.cover.candidate(&self.forms, random)?;
                Some((p, cap.normal))
            }
            None => self.patches[part - self.caps.len()].candidate(&self.forms, random),
        }
    }
}

/// The cells are left out: there can be many thousands of them.
impl<const D: usize> fmt::Debug for Formula<D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Formula")
            .field("text", &self.text)
            .field("low", &self.whole[0])
            .field("high", &self.whole[1])
            .finish_non_exhaustive()
    }
}

impl<const D: usize> Shape<D> for Formula<D> {
    fn interior_point(&self, random: &mut Uniform) -> [f64; D] {
        try_until_found(random, |random| self.interior_candidate(random))
    }

    fn surface_point(&self, random: &mut Uniform) -> [f64; D] {
        try_until_found(random, |random| self.surface_candidate(random)).0
    }

    fn fill_interior_even(&self, out: &mut [[f64; D]], seed: u64) {
        even::fill_in_box(self, out, seed);
    }
}

impl<const D: usize> Region<D> for Formula<D> {
    fn contains(&self, p: [f64; D]) -> bool {
        is_in_box(self.whole, p) && self.parts.forms[0].value(p) < 0.0
    }

    /// It is not the smallest box, but it is never larger than the box of the
    /// formula.
    fn bounds(&self) -> [[f64; D]; 2] {
        self.parts.interior.around()
    }

    /// It is never known.
    fn interior_size(&self) -> Option<f64> {
        None
    }

    /// These numbers are proven. The first one counts the cells that are
    /// inside, and the second one counts all the cells that can hold a point.
    fn interior_size_bounds(&self) -> [f64; 2] {
        self.parts.interior.size_bounds
    }

    /// It is never known.
    fn surface_size(&self) -> Option<f64> {
        None
    }

    fn interior_candidate(&self, random: &mut Uniform) -> Option<[f64; D]> {
        self.parts.interior.candidate(&self.parts.forms, random)
    }

    fn interior_cover(&self) -> f64 {
        self.parts.interior.size
    }

    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; D], [f64; D])> {
        self.parts.surface_candidate(random)
    }

    fn surface_cover(&self) -> f64 {
        self.parts.surface_cover
    }
}
