//! Tells if a point is inside a closed mesh.
//!
//! The rule is the one of the interior points: count the triangles below the
//! point, and an odd number means inside. To look at few triangles, the mesh
//! is seen along one axis, and this flat view is cut into equal cells. Each
//! cell has a list of the triangles that can be above or below its points.

use crate::{
    flat::{scale, snap, surrounds, turn},
    hull::height,
    region::{box_around, edges_of, is_in_box},
};

type Triangle = [[f64; 3]; 3];

/// The most cells along one side of the flat view.
const MOST_CELLS: usize = 1024;
/// The most entries in the lists, for each triangle of the mesh.
const ENTRIES_PER_TRIANGLE: usize = 8;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Lookup {
    /// Divides the coordinates, to bring them between -2 and 2.
    power: f64,
    /// The box around the mesh, after this division.
    bounds: [[f64; 3]; 2],
    /// The axis to look along.
    axis: usize,
    /// The number of cells along each side.
    side: usize,
    /// List i goes from entry `starts[i]` to entry `starts[i + 1]`.
    starts: Vec<u32>,
    entries: Vec<u32>,
}

impl Lookup {
    /// The triangles must have an interior.
    pub(super) fn new(triangles: &[Triangle]) -> Self {
        let mut scaled = triangles.to_vec();
        let power = scale(scaled.as_flattened_mut());
        for v in scaled.iter_mut().flatten().flatten() {
            *v = snap(*v);
        }
        let bounds = box_around(scaled.as_flattened());
        let finest = (triangles.len() as f64).sqrt().ceil() as usize;
        let mut best: Option<(f64, Self)> = None;
        for axis in 0..3 {
            let mut lookup = Self {
                power,
                bounds,
                axis,
                side: finest.min(MOST_CELLS),
                starts: Vec::new(),
                entries: Vec::new(),
            };
            // With long triangles, many small cells would need long lists.
            let most = ENTRIES_PER_TRIANGLE * triangles.len();
            while lookup.side > 1 && lookup.count(&scaled) > most {
                lookup.side = lookup.side.div_ceil(2);
            }
            let cells = lookup.side * lookup.side;
            let tests = lookup.count(&scaled) as f64 / cells as f64;
            if best.as_ref().is_none_or(|(least, _)| tests < *least) {
                best = Some((tests, lookup));
            }
        }
        let (_, mut lookup) = best.expect("there are 3 axes");
        lookup.make_lists(&scaled);
        lookup
    }

    /// Tells if a point is inside. The triangles must be those of `new`.
    pub(super) fn contains(&self, triangles: &[Triangle], p: [f64; 3]) -> bool {
        let p = self.scaled(p);
        if !is_in_box(self.bounds, p) {
            return false;
        }
        let [i, j] = self.cell(p);
        let list = i * self.side + j;
        let [first, last] = [list, list + 1].map(|i| self.starts[i] as usize);
        let below = self.entries[first..last]
            .iter()
            .filter(|i| self.is_above(p, triangles[**i as usize]));
        below.count() % 2 == 1
    }

    fn scaled(&self, p: [f64; 3]) -> [f64; 3] {
        p.map(|v| snap(v / self.power))
    }

    /// Returns the two coordinates of the flat view.
    fn seen(&self, p: [f64; 3]) -> [f64; 2] {
        [p[(self.axis + 1) % 3], p[(self.axis + 2) % 3]]
    }

    /// Returns the place of the cell of a point. A larger coordinate never
    /// gives a smaller place, even with rounding.
    fn cell(&self, p: [f64; 3]) -> [usize; 2] {
        let [low, high] = self.bounds.map(|corner| self.seen(corner));
        let p = self.seen(p);
        [0, 1].map(|i| {
            let place = (p[i] - low[i]) / (high[i] - low[i]) * self.side as f64;
            (place as usize).min(self.side - 1)
        })
    }

    /// Returns the first and the last cell of a triangle, along each side.
    /// There is none when the triangle has no area in the flat view.
    fn cells(&self, triangle: &Triangle) -> Option<[[usize; 2]; 2]> {
        if turn(triangle.map(|p| self.seen(p))) == 0.0 {
            return None;
        }
        Some(box_around(triangle).map(|corner| self.cell(corner)))
    }

    fn count(&self, scaled: &[Triangle]) -> usize {
        let cells = scaled.iter().filter_map(|t| self.cells(t));
        cells
            .map(|[first, last]| (last[0] - first[0] + 1) * (last[1] - first[1] + 1))
            .sum()
    }

    fn make_lists(&mut self, scaled: &[Triangle]) {
        let mut pairs = Vec::with_capacity(self.count(scaled));
        for (number, triangle) in scaled.iter().enumerate() {
            let Some([first, last]) = self.cells(triangle) else {
                continue;
            };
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

    /// Tells if a point is exactly above a triangle, along the axis.
    fn is_above(&self, p: [f64; 3], triangle: Triangle) -> bool {
        let triangle = triangle.map(|v| self.scaled(v));
        let flat = triangle.map(|v| self.seen(v));
        // Seen from the top, a triangle can turn in both directions.
        surrounds(edges_of(flat), self.seen(p)) && height(triangle, p) * turn(flat) > 0.0
    }
}
