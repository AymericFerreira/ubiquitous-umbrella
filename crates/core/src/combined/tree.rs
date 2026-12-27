//! Which leaves a combination has, and how they go together.

use std::sync::Arc;

use crate::{
    flat::{pick, to_limits},
    Region, Uniform,
};

/// The simple shapes at the ends of the tree. A node knows them by number.
pub(super) type Leaves<const D: usize> = [Arc<dyn Region<D>>];

#[derive(Debug, Clone)]
pub(super) enum Node {
    Leaf(usize),
    Union {
        parts: Vec<Node>,
        /// Share of the cover taken by each part and the parts before it.
        limits: Vec<f64>,
    },
    Intersection {
        parts: Vec<Node>,
        /// The part with the smallest cover. The points come from it.
        smallest: usize,
    },
    Difference {
        from: Box<Node>,
        removed: Vec<Node>,
    },
}

impl Node {
    pub(super) fn union<const D: usize>(self, other: Self, leaves: &Leaves<D>) -> Self {
        let mut parts = Vec::new();
        for node in [self, other] {
            // a | b | c is one node, not two. Then the tree stays low.
            match node {
                Self::Union { parts: inner, .. } => parts.extend(inner),
                node => parts.push(node),
            }
        }
        let mut limits: Vec<_> = parts.iter().map(|part| part.cover(leaves)).collect();
        to_limits(&mut limits);
        Self::Union { parts, limits }
    }

    pub(super) fn intersection<const D: usize>(self, other: Self, leaves: &Leaves<D>) -> Self {
        let mut parts = Vec::new();
        for node in [self, other] {
            match node {
                Self::Intersection { parts: inner, .. } => parts.extend(inner),
                node => parts.push(node),
            }
        }
        let covers: Vec<_> = parts.iter().map(|part| part.cover(leaves)).collect();
        let smallest = (0..parts.len()).min_by(|i, j| covers[*i].total_cmp(&covers[*j]));
        Self::Intersection {
            parts,
            smallest: smallest.unwrap_or(0),
        }
    }

    pub(super) fn difference<const D: usize>(self, other: Self, _: &Leaves<D>) -> Self {
        // To remove b | c is to remove b, and then c.
        let others = match other {
            Self::Union { parts, .. } => parts,
            node => vec![node],
        };
        match self {
            Self::Difference { from, mut removed } => {
                removed.extend(others);
                Self::Difference { from, removed }
            }
            node => Self::Difference {
                from: Box::new(node),
                removed: others,
            },
        }
    }

    /// The nodes just below this one.
    fn children(&self) -> impl Iterator<Item = &Node> {
        let (first, others): (Option<&Node>, &[Node]) = match self {
            Self::Leaf(_) => (None, &[]),
            Self::Union { parts, .. } | Self::Intersection { parts, .. } => (None, parts),
            Self::Difference { from, removed } => (Some(from), removed),
        };
        first.into_iter().chain(others)
    }

    /// The number of nodes on the longest way down.
    pub(super) fn levels(&self) -> usize {
        1 + self.children().map(Self::levels).max().unwrap_or(0)
    }

    /// Adds a number to the number of each leaf.
    pub(super) fn shift(&mut self, by: usize) {
        match self {
            Self::Leaf(leaf) => *leaf += by,
            Self::Union { parts, .. } | Self::Intersection { parts, .. } => {
                parts.iter_mut().for_each(|part| part.shift(by));
            }
            Self::Difference { from, removed } => {
                from.shift(by);
                removed.iter_mut().for_each(|part| part.shift(by));
            }
        }
    }

    pub(super) fn contains<const D: usize>(&self, leaves: &Leaves<D>, p: [f64; D]) -> bool {
        let is_in = |node: &Self| node.contains(leaves, p);
        match self {
            Self::Leaf(leaf) => leaves[*leaf].contains(p),
            Self::Union { parts, .. } => parts.iter().any(is_in),
            Self::Intersection { parts, .. } => parts.iter().all(is_in),
            Self::Difference { from, removed } => is_in(from) && !removed.iter().any(is_in),
        }
    }

    /// Tries once to make a uniform point. The chance to get one is the size
    /// of this node divided by its cover. So a small volume v inside gets a
    /// point with the chance v / cover, in every node. This is why the nodes
    /// can be used inside each other, without knowing their size.
    ///
    /// A refused point must go back to the very start. A second try in the
    /// same part would give too many points to a part that refuses many.
    ///
    /// It must never use [`Uniform::detour`]. The caller is already in one,
    /// and a detour of a detour gives numbers that other points also use.
    pub(super) fn candidate<const D: usize>(
        &self,
        leaves: &Leaves<D>,
        random: &mut Uniform,
    ) -> Option<[f64; D]> {
        let holds = |nodes: &[Self], p| nodes.iter().any(|node| node.contains(leaves, p));
        match self {
            Self::Leaf(leaf) => leaves[*leaf].interior_candidate(random),
            Self::Union { parts, limits } => {
                // Where parts overlap, only the first one gives points.
                let part = pick(limits, random);
                let p = parts[part].candidate(leaves, random)?;
                (!holds(&parts[..part], p)).then_some(p)
            }
            Self::Intersection { parts, smallest } => {
                let p = parts[*smallest].candidate(leaves, random)?;
                let mut others = parts.iter().enumerate().filter(|(i, _)| i != smallest);
                others
                    .all(|(_, part)| part.contains(leaves, p))
                    .then_some(p)
            }
            Self::Difference { from, removed } => {
                let p = from.candidate(leaves, random)?;
                (!holds(removed, p)).then_some(p)
            }
        }
    }

    /// The size of the space in which `candidate` looks for points.
    pub(super) fn cover<const D: usize>(&self, leaves: &Leaves<D>) -> f64 {
        let covers = |nodes: &[Self]| -> Vec<_> { nodes.iter().map(|n| n.cover(leaves)).collect() };
        match self {
            Self::Leaf(leaf) => leaves[*leaf].interior_cover(),
            Self::Union { parts, .. } => covers(parts).iter().sum(),
            Self::Intersection { parts, smallest } => parts[*smallest].cover(leaves),
            Self::Difference { from, .. } => from.cover(leaves),
        }
    }

    /// The size is never below the first number, or above the second one.
    pub(super) fn size_bounds<const D: usize>(&self, leaves: &Leaves<D>) -> [f64; 2] {
        let bounds = |node: &Self| node.size_bounds(leaves);
        match self {
            Self::Leaf(leaf) => leaves[*leaf].interior_size_bounds(),
            // At least the largest part, and at most all the parts apart.
            Self::Union { parts, .. } => parts.iter().map(bounds).fold([0.0; 2], |sum, size| {
                [sum[0].max(size[0]), sum[1] + size[1]]
            }),
            // Nothing, or all of the smallest part.
            Self::Intersection { parts, .. } => {
                let most = parts.iter().map(|part| bounds(part)[1]);
                [0.0, most.fold(f64::INFINITY, f64::min)]
            }
            // The other parts can take all their size away, or nothing.
            Self::Difference { from, removed } => {
                let [least, most] = bounds(from);
                let taken: f64 = removed.iter().map(|part| bounds(part)[1]).sum();
                [(least - taken).max(0.0), most]
            }
        }
    }

    /// Returns a box around the shape. It can be too large.
    pub(super) fn bounds<const D: usize>(&self, leaves: &Leaves<D>) -> [[f64; D]; 2] {
        let join = |pick_low: fn(f64, f64) -> f64, pick_high: fn(f64, f64) -> f64| {
            let mut boxes = self.children().map(|node| node.bounds(leaves));
            let first = boxes.next().unwrap_or([[0.0; D]; 2]);
            boxes.fold(first, |[low, high], [other_low, other_high]| {
                [
                    std::array::from_fn(|i| pick_low(low[i], other_low[i])),
                    std::array::from_fn(|i| pick_high(high[i], other_high[i])),
                ]
            })
        };
        match self {
            Self::Leaf(leaf) => leaves[*leaf].bounds(),
            Self::Union { .. } => join(f64::min, f64::max),
            Self::Intersection { .. } => join(f64::max, f64::min),
            Self::Difference { from, .. } => from.bounds(leaves),
        }
    }
}
