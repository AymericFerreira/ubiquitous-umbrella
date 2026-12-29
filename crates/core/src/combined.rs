mod tree;

use std::sync::Arc;

use crate::{
    even,
    flat::{pick, to_limits},
    Region, Shape, ShapeError, Uniform,
};
use tree::{Leaves, Node};

/// The first tries decide if enough is left of a combination. About one in
/// 100 000 must give a point. So the search for a point never takes too long.
const TRIAL_POINTS: usize = 1 << 20;
const TRIAL_HITS: usize = 8;

/// The step to each side of a surface, as a share of the largest coordinate.
/// It is 256 times the rounding error of this coordinate. The errors of a
/// point and of `contains` are only a few times the rounding error.
const STEP: f64 = 1.0 / (1u64 << 44) as f64;
/// Each part must be thicker than this many steps, almost everywhere.
const THINNEST_IN_STEPS: f64 = 1024.0;
const THICKNESS_TRIALS: usize = 1024;
const MOST_THIN_POINTS: usize = 10;

/// The most levels of combinations inside each other. Each level uses some
/// memory of the thread, and a thread has only little of it.
const MOST_LEVELS: usize = 200;

/// A shape made from two other shapes, in 2D or in 3D.
///
/// - [`Combined::union`]: the points in one shape, or in the other, or in both.
/// - [`Combined::intersection`]: the points in both shapes.
/// - [`Combined::difference`]: the points in the first shape, but not in the
///   second one.
///
/// Every [`Region`] can be a part, also a [`Mesh`](crate::Mesh) or another
/// combination. An [`Arc`] of a shape can be a part too, so a large mesh is
/// not copied.
///
/// ```
/// use ubiquitous_umbrella::{Combined, Cuboid, Cylinder, Region, Shape};
///
/// // A block with a round hole through it.
/// let block = Cuboid::new([2.0, 2.0, 1.0], [0.0; 3])?;
/// let drill = Cylinder::new(0.5, 3.0, [0.0; 3])?;
/// let drilled = Combined::difference(block, drill)?;
/// let inside = drilled.sample_interior(1000, 42);
/// let on_surface = drilled.sample_surface(1000, 42);
/// assert!(!drilled.contains([0.0; 3]));
/// # Ok::<(), ubiquitous_umbrella::ShapeError>(())
/// ```
///
/// The points are uniform, and no volume is estimated for this. Points are
/// made in the parts, and those at a wrong place are refused.
///
/// The surface is the boundary of the result:
///
/// - Two solids that share a face become one solid, without a wall between
///   them.
/// - Where the surfaces of two parts are at the same place, the points are not
///   doubled.
///
/// To decide if a point is on the boundary, the package looks a very small
/// step to each side of it. The step is at most 1.2e-13 times the largest
/// coordinate of the parts, and at most about 1/1000 of the thickness of each
/// part. So these two errors are possible:
///
/// - Points closer than about one step to a line where two surfaces cross can
///   be missing, or be there when they should not.
/// - Two surfaces closer than one step count as one surface.
///
/// A combination gives an error when the search for a point would be too slow:
/// when almost nothing is left of the parts, or when the surface that is left
/// is much smaller than the surfaces of the parts.
#[derive(Debug, Clone)]
pub struct Combined<const D: usize> {
    leaves: Vec<Arc<dyn Region<D>>>,
    tree: Node,
    interior_cover: f64,
    surface_cover: f64,
    /// Share of the surfaces taken by each leaf and the leaves before it.
    surface_limits: Vec<f64>,
    step: f64,
}

impl<const D: usize> Combined<D> {
    /// Joins two shapes: the points in at least one of them.
    pub fn union(
        a: impl Region<D> + 'static,
        b: impl Region<D> + 'static,
    ) -> Result<Self, ShapeError> {
        Self::new(a, b, Node::union)
    }

    /// Keeps the common part of two shapes: the points in both of them.
    pub fn intersection(
        a: impl Region<D> + 'static,
        b: impl Region<D> + 'static,
    ) -> Result<Self, ShapeError> {
        Self::new(a, b, Node::intersection)
    }

    /// Removes the second shape from the first one: the points in `a` that are
    /// not in `b`.
    pub fn difference(
        a: impl Region<D> + 'static,
        b: impl Region<D> + 'static,
    ) -> Result<Self, ShapeError> {
        Self::new(a, b, Node::difference)
    }

    fn new(
        a: impl Region<D> + 'static,
        b: impl Region<D> + 'static,
        join: fn(Node, Node, &Leaves<D>) -> Node,
    ) -> Result<Self, ShapeError> {
        a.check_interior()?;
        b.check_interior()?;
        let mut leaves = Vec::new();
        // The thickness of the leaves was already tested with these steps.
        let mut tested = Vec::new();
        let first = add(a, &mut leaves, &mut tested);
        let second = add(b, &mut leaves, &mut tested);

        let step = step(&leaves)?;
        for (leaf, tested) in leaves.iter().zip(tested) {
            if tested != Some(step) && is_thin(&**leaf, THINNEST_IN_STEPS * step) {
                return Err(ShapeError::PartTooThin);
            }
        }

        let tree = join(first, second, &leaves);
        if tree.levels() > MOST_LEVELS {
            return Err(ShapeError::TooManyLevels);
        }
        let interior_cover = tree.cover(&leaves);
        let mut surface_limits: Vec<_> = leaves.iter().map(|leaf| leaf.surface_cover()).collect();
        let surface_cover: f64 = surface_limits.iter().sum();
        if !interior_cover.is_normal() || !surface_cover.is_normal() {
            return Err(ShapeError::SizesOutOfRange);
        }
        to_limits(&mut surface_limits);
        let combined = Self {
            leaves,
            tree,
            interior_cover,
            surface_cover,
            surface_limits,
            step,
        };
        if is_rare(|random| combined.interior_candidate(random).is_some()) {
            return Err(ShapeError::NothingLeft);
        }
        if is_rare(|random| combined.surface_candidate(random).is_some()) {
            return Err(ShapeError::SurfaceTooSmall);
        }
        Ok(combined)
    }
}

/// Adds the leaves of a part to the list, and returns its tree.
fn add<const D: usize>(
    part: impl Region<D> + 'static,
    leaves: &mut Vec<Arc<dyn Region<D>>>,
    tested: &mut Vec<Option<f64>>,
) -> Node {
    let count = leaves.len();
    if let Some(combined) = part.as_combined() {
        leaves.extend(combined.leaves.iter().cloned());
        tested.resize(leaves.len(), Some(combined.step));
        let mut tree = combined.tree.clone();
        tree.shift(count);
        tree
    } else {
        leaves.push(Arc::new(part));
        tested.push(None);
        Node::Leaf(count)
    }
}

/// Returns the step to each side of a surface. All the leaves have the same
/// one, because the rounding errors of a large leaf are also there when a
/// point of a small leaf is tested.
fn step<const D: usize>(leaves: &Leaves<D>) -> Result<f64, ShapeError> {
    let largest = leaves
        .iter()
        .flat_map(|leaf| leaf.bounds())
        .flatten()
        .fold(0.0f64, |max, v| max.max(v.abs()));
    // A power of two rarely changes when a leaf is added, so the leaves are
    // rarely tested again.
    const EXPONENT: u64 = 0x7FF0_0000_0000_0000;
    let power = 2.0 * f64::from_bits(largest.to_bits() & EXPONENT);
    let step = power * STEP;
    if step.is_normal() {
        Ok(step)
    } else {
        Err(ShapeError::SizesOutOfRange)
    }
}

/// Returns the points at a distance `step` on each side of a surface.
#[inline]
fn sides<const D: usize>(p: [f64; D], normal: [f64; D], step: f64) -> [[f64; D]; 2] {
    [step, -step].map(|step| std::array::from_fn(|i| p[i] + step * normal[i]))
}

/// Tells if a leaf is thinner than a length. Then a step from its surface to
/// the inside goes out again on the other side.
fn is_thin<const D: usize>(leaf: &dyn Region<D>, thickness: f64) -> bool {
    let mut random = Uniform::new(0, 0);
    let mut thin = 0;
    for _ in 0..THICKNESS_TRIALS {
        if let Some((p, normal)) = leaf.surface_candidate(&mut random) {
            let [first, second] = sides(p, normal, thickness);
            thin += usize::from(!leaf.contains(first) && !leaf.contains(second));
        }
    }
    thin > MOST_THIN_POINTS
}

/// Tells if a try gives a point too rarely.
pub(crate) fn is_rare(mut works: impl FnMut(&mut Uniform) -> bool) -> bool {
    let mut random = Uniform::new(0, 0);
    let hits = (0..TRIAL_POINTS).filter(|_| works(&mut random));
    hits.take(TRIAL_HITS).count() < TRIAL_HITS
}

/// Tries until there is a point.
///
/// Each point uses one number of the stream, and takes all its other numbers
/// from a detour. So the numbers of point `i` are at a known place, whatever
/// the parts are and however many tries the points before it needed.
pub(crate) fn try_until_found<T>(
    random: &mut Uniform,
    mut candidate: impl FnMut(&mut Uniform) -> Option<T>,
) -> T {
    random.unit();
    let mut random = random.detour();
    loop {
        if let Some(found) = candidate(&mut random) {
            return found;
        }
    }
}

impl<const D: usize> Shape<D> for Combined<D> {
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

impl<const D: usize> Region<D> for Combined<D> {
    fn contains(&self, p: [f64; D]) -> bool {
        self.tree.contains(&self.leaves, p)
    }

    fn bounds(&self) -> [[f64; D]; 2] {
        self.tree.bounds(&self.leaves)
    }

    /// It is never known.
    fn interior_size(&self) -> Option<f64> {
        None
    }

    /// These numbers use only the sizes of the parts, and not their places. So
    /// they can be far from each other.
    fn interior_size_bounds(&self) -> [f64; 2] {
        self.tree.size_bounds(&self.leaves)
    }

    /// It is never known.
    fn surface_size(&self) -> Option<f64> {
        None
    }

    fn interior_candidate(&self, random: &mut Uniform) -> Option<[f64; D]> {
        self.tree.candidate(&self.leaves, random)
    }

    fn interior_cover(&self) -> f64 {
        self.interior_cover
    }

    /// A point of a leaf is on the surface of the combination when only one of
    /// its two sides is inside.
    ///
    /// Where the surfaces of two leaves are at the same place, both leaves
    /// give points. Only the first one keeps them.
    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; D], [f64; D])> {
        let leaf = pick(&self.surface_limits, random);
        let (p, normal) = self.leaves[leaf].surface_candidate(random)?;
        let [first, second] = sides(p, normal, self.step);
        let ends_here = |leaf: &Arc<dyn Region<D>>| leaf.contains(first) != leaf.contains(second);
        // A mesh can have two faces at the same place, with the inside on both
        // sides. Nothing ends there.
        let is_first = ends_here(&self.leaves[leaf]) && !self.leaves[..leaf].iter().any(ends_here);
        (is_first && self.contains(first) != self.contains(second)).then_some((p, normal))
    }

    fn surface_cover(&self) -> f64 {
        self.surface_cover
    }

    fn as_combined(&self) -> Option<&Combined<D>> {
        Some(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Capsule, Cuboid, Ellipsoid};

    #[test]
    fn each_point_uses_one_number_of_the_stream() {
        // The parts need different amounts of numbers, and many second tries.
        let egg = Ellipsoid::new([1.0, 0.2, 0.3], [0.0; 3]).unwrap();
        let pill = Capsule::new(0.3, 1.0, [0.1; 3]).unwrap();
        let block = Cuboid::new([0.5; 3], [0.0; 3]).unwrap();
        let shape = Combined::difference(Combined::union(egg, pill).unwrap(), block).unwrap();
        let mut random = Uniform::new(1, 5);
        let mut straight = Uniform::new(1, 5);
        for _ in 0..100 {
            shape.interior_point(&mut random);
            shape.surface_point(&mut random);
            straight.unit();
            straight.unit();
        }
        assert_eq!(random.unit(), straight.unit());
    }
}
