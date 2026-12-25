//! Tells if a point is inside a closed mesh.
//!
//! The rule is the one of the interior points: count the triangles below the
//! point, and see what the count means. To look at few triangles, the mesh
//! is seen along one axis, and this flat view is cut into equal cells. Each
//! cell has a list of the triangles that can be above or below its points.

use crate::{
    flat::{scale, snap, surrounds, turn},
    hull::height,
    region::{box_around, edges_of, is_in_box},
    solid::Rule,
};

type Triangle = [[f64; 3]; 3];

/// The most cells along one side of the flat view.
const MOST_CELLS: usize = 1024;
/// The most entries in the lists, for each triangle of the mesh.
const ENTRIES_PER_TRIANGLE: usize = 8;

/// The last axis goes up. The coordinates are between -2 and 2.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Lookup {
    /// The mesh is divided by this number.
    power: f64,
    /// The axis of the mesh that goes up here.
    axis: usize,
    /// The triangles that can be seen from the top. Their corners turn
    /// counterclockwise there.
    triangles: Vec<Triangle>,
    /// +1 or -1 for each triangle: the side that it shows to the top.
    signs: Vec<i32>,
    rule: Rule,
    bounds: [[f64; 3]; 2],
    /// The number of cells along each side.
    side: usize,
    /// List i goes from entry `starts[i]` to entry `starts[i + 1]`.
    starts: Vec<u32>,
    entries: Vec<u32>,
}

impl Lookup {
    /// The triangles must have an interior.
    pub(super) fn new(triangles: &[Triangle], rule: Rule) -> Self {
        let mut scaled = triangles.to_vec();
        let power = scale(scaled.as_flattened_mut());
        let mut best: Option<(f64, Self)> = None;
        for axis in 0..3 {
            let mut lookup = Self::along(axis, &scaled, rule, power);
            // With long triangles, many small cells would need long lists.
            let most = ENTRIES_PER_TRIANGLE * lookup.triangles.len();
            while lookup.side > 1 && lookup.count() > most {
                lookup.side = lookup.side.div_ceil(2);
            }
            let tests = lookup.count() as f64 / (lookup.side * lookup.side) as f64;
            if best.as_ref().is_none_or(|(least, _)| tests < *least) {
                best = Some((tests, lookup));
            }
        }
        let (_, mut lookup) = best.expect("there are 3 axes");
        lookup.make_lists();
        lookup
    }

    /// Turns the mesh, to look along an axis. The lists are still empty.
    fn along(axis: usize, scaled: &[Triangle], rule: Rule, power: f64) -> Self {
        let turned = scaled.iter().map(|t| t.map(|p| seen_along(axis, p)));
        let visible = turned.filter_map(|[a, b, c]| {
            let area = turn([a, b, c].map(|[x, y, _]| [x, y]));
            let is_visible = area != 0.0;
            is_visible.then_some(if area < 0.0 {
                ([a, c, b], -1)
            } else {
                ([a, b, c], 1)
            })
        });
        let (triangles, signs): (Vec<_>, Vec<_>) = visible.unzip();
        let finest = (triangles.len() as f64).sqrt().ceil() as usize;
        Self {
            power,
            axis,
            bounds: box_around(triangles.as_flattened()),
            triangles,
            signs,
            rule,
            side: finest.clamp(1, MOST_CELLS),
            starts: Vec::new(),
            entries: Vec::new(),
        }
    }

    pub(super) fn contains(&self, p: [f64; 3]) -> bool {
        let p = seen_along(self.axis, p.map(|v| v / self.power));
        if !is_in_box(self.bounds, p) {
            return false;
        }
        let [i, j] = self.cell(p);
        let list = i * self.side + j;
        let [first, last] = [list, list + 1].map(|i| self.starts[i] as usize);
        let below = self.entries[first..last]
            .iter()
            .map(|i| *i as usize)
            .filter(|i| is_above(p, self.triangles[*i]));
        self.rule.is_inside(below.map(|i| self.signs[i]).sum())
    }

    /// Returns the place of the cell of a point. A larger coordinate never
    /// gives a smaller place, even with rounding.
    fn cell(&self, p: [f64; 3]) -> [usize; 2] {
        let [low, high] = self.bounds;
        [0, 1].map(|i| {
            let place = (p[i] - low[i]) / (high[i] - low[i]) * self.side as f64;
            (place as usize).min(self.side - 1)
        })
    }

    /// Returns the first and the last cell of a triangle, along each side.
    fn cells(&self, triangle: &Triangle) -> [[usize; 2]; 2] {
        box_around(triangle).map(|corner| self.cell(corner))
    }

    /// Counts the entries of all the lists.
    fn count(&self) -> usize {
        let cells = self.triangles.iter().map(|t| self.cells(t));
        cells
            .map(|[first, last]| (last[0] - first[0] + 1) * (last[1] - first[1] + 1))
            .sum()
    }

    fn make_lists(&mut self) {
        let mut pairs = Vec::with_capacity(self.count());
        for (number, triangle) in self.triangles.iter().enumerate() {
            let [first, last] = self.cells(triangle);
            for i in first[0]..=last[0] {
                let lists = (first[1]..=last[1]).map(|j| i * self.side + j);
                pairs.extend(lists.map(|list| (list as u32, number as u32)));
            }
        }
        pairs.sort_unstable();
        self.starts = (0..=self.side * self.side)
            .map(|list| pairs.partition_point(|(l, _)| (*l as usize) < list) as u32)
            .collect();
        self.entries = pairs.into_iter().map(|(_, number)| number).collect();
    }
}

/// Turns a point, so that this axis goes up.
fn seen_along(axis: usize, p: [f64; 3]) -> [f64; 3] {
    [1, 2, 3].map(|i| snap(p[(axis + i) % 3]))
}

/// Tells if a point is exactly above a triangle.
#[inline]
fn is_above(p: [f64; 3], triangle: Triangle) -> bool {
    // Most triangles of a list are not below the point. The simple tests come
    // first, because the exact ones are slower.
    let [low, high] = box_around(&triangle);
    if p[2] <= low[2] || p[1] < low[1] || p[1] > high[1] {
        return false;
    }
    surrounds(edges_of(triangle.map(|[x, y, _]| [x, y])), [p[0], p[1]])
        && (p[2] > high[2] || height(triangle, p) > 0.0)
}
