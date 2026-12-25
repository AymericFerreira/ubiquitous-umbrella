//! A fast search for the boxes that touch another box.

use crate::solid::box_around;

/// The lowest and the highest corner of a box.
pub(crate) type Bounds = [[f64; 3]; 2];

/// Groups of this many boxes are not cut again.
const FEW_BOXES: usize = 4;

/// Boxes in groups, and groups in larger groups.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Tree {
    /// The numbers of the boxes. Each node has a part of this list.
    order: Vec<u32>,
    bounds: Vec<Bounds>,
    nodes: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq)]
struct Node {
    bounds: Bounds,
    first: usize,
    last: usize,
    /// The first half is the next node. This is the number of the other half,
    /// or 0 for a node that is not cut.
    second_half: usize,
}

impl Tree {
    pub(crate) fn new(bounds: Vec<Bounds>) -> Self {
        let mut tree = Self {
            order: (0..bounds.len() as u32).collect(),
            bounds,
            nodes: Vec::new(),
        };
        if !tree.order.is_empty() {
            tree.add_node(0, tree.order.len());
        }
        tree
    }

    fn add_node(&mut self, first: usize, last: usize) {
        let all: Vec<_> = self.order[first..last]
            .iter()
            .map(|i| self.bounds[*i as usize])
            .collect();
        let [low, high] = box_around(all.as_flattened());
        let number = self.nodes.len();
        self.nodes.push(Node {
            bounds: [low, high],
            first,
            last,
            second_half: 0,
        });
        if last - first <= FEW_BOXES {
            return;
        }
        let size = |axis: &usize| high[*axis] - low[*axis];
        let axis = (0..3).max_by(|p, q| size(p).total_cmp(&size(q)));
        let axis = axis.unwrap_or(0);
        let bounds = &self.bounds;
        let middle = |i: u32| bounds[i as usize][0][axis] + bounds[i as usize][1][axis];
        let half = (last - first) / 2;
        self.order[first..last].select_nth_unstable_by(half, |p, q| {
            middle(*p).total_cmp(&middle(*q)).then(p.cmp(q))
        });
        self.add_node(first, first + half);
        self.nodes[number].second_half = self.nodes.len();
        self.add_node(first + half, last);
    }

    /// Calls `found` for each box that touches this one, in no useful order.
    #[inline]
    pub(crate) fn for_each_touching(&self, target: Bounds, mut found: impl FnMut(usize)) {
        let touches = |[low, high]: &Bounds| {
            (0..3).all(|i| low[i] <= target[1][i] && target[0][i] <= high[i])
        };
        // Each level of the tree halves the boxes, so 64 is always enough.
        let mut waiting = [0; 64];
        let mut count = usize::from(!self.nodes.is_empty());
        while count > 0 {
            count -= 1;
            let number = waiting[count];
            let node = &self.nodes[number];
            if !touches(&node.bounds) {
                continue;
            }
            if node.second_half == 0 {
                for &i in &self.order[node.first..node.last] {
                    if touches(&self.bounds[i as usize]) {
                        found(i as usize);
                    }
                }
            } else {
                waiting[count] = node.second_half;
                waiting[count + 1] = number + 1;
                count += 2;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Uniform;

    #[test]
    fn the_tree_finds_all_the_boxes() {
        let mut random = Uniform::new(1, 0);
        let mut any_box = |size: f64| {
            let low = [0; 3].map(|_| (random.range(0.0, 1.0) * 20.0).round() / 20.0);
            [low, low.map(|v| v + random.range(0.0, size))]
        };
        for count in [0, 1, 4, 5, 300] {
            let bounds: Vec<Bounds> = (0..count).map(|_| any_box(0.2)).collect();
            let tree = Tree::new(bounds.clone());
            for _ in 0..200 {
                let target = any_box(0.3);
                let mut found = Vec::new();
                tree.for_each_touching(target, |i| found.push(i));
                found.sort_unstable();
                let touches = |i: &usize| {
                    let [low, high] = bounds[*i];
                    (0..3).all(|k| low[k] <= target[1][k] && target[0][k] <= high[k])
                };
                let expected: Vec<_> = (0..count).filter(touches).collect();
                assert_eq!(found, expected);
            }
        }
    }
}
