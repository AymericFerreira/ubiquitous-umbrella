//! Uniform points inside a closed mesh.
//!
//! The solid is covered by boxes that do not overlap. A box is picked by its
//! volume, and then a uniform point in it. Points outside the solid are
//! refused, and then all starts again with a new box. So the points that stay
//! are uniform in the solid, whatever the boxes are. The boxes only change the
//! speed.
//!
//! All the boxes are made like this. Look at the mesh from the top, and cut
//! this flat view into rectangles, called cells. The faces cut the column
//! below each cell into slabs:
//!
//! - no face in the slab, and an even number of faces above it: it is outside,
//!   so it is never picked;
//! - no face in the slab, and an odd number of faces above it: it is inside, so
//!   its points need no test;
//! - faces in the slab: its points need a test, with these faces only.
//!
//! Cells are cut in two until few points need a test. Only basic operations
//! are used here, so every system makes the same boxes.
//!
//! In a thin wall, most candidates are refused, even with many boxes. Such a
//! solid is cut into exact pieces: see `pieces.rs`.

use std::{cmp::Ordering, collections::BinaryHeap};

use crate::{
    even,
    flat::{cross, dot, minus, pick, snap, surrounds, to_limits, turn},
    hull::height,
    pieces::Pieces,
    ShapeError, Uniform,
};

pub(crate) type Triangle = [[f64; 3]; 3];

/// Cells used to compare the directions to look from.
const TRIAL_CELLS: usize = 256;
/// The most cells. Only thin shapes need so many.
const MOST_CELLS: usize = 50_000;
/// Each cell can hold many faces, so the work is limited too. This is the
/// most faces to place in cells, for each face of the mesh and in total.
const WORK_PER_FACE: usize = 100;
const LEAST_WORK: usize = 1_000_000;

/// The first candidates decide if the mesh has a real volume. About one in
/// 100 000 must be inside. So the search for a point never takes too long.
const TRIAL_POINTS: usize = 1 << 20;
const TRIAL_HITS: usize = 8;

/// A solid is cut into exact pieces when fewer candidates than this are inside.
const FEWEST_INSIDE: f64 = 0.5;
/// With this many cells, a first look at the candidates. 12 times more cells
/// can make the walls of the boxes about 3.5 times thinner. So if fewer than
/// `HOPELESS` are inside now, `FEWEST_INSIDE` cannot be reached.
const FIRST_LOOK_CELLS: usize = 4_096;
const HOPELESS: f64 = 0.1;
/// Candidates to measure the share that is inside.
const MEASURE_POINTS: usize = 4_096;

/// A solid thinner than this, for a size of about 1, is only rounding errors.
const NOISE: f64 = 2e-15;
/// The error of a height that is computed on the side of a cell.
const ROUNDING: f64 = 1e-15;

/// Tells which points are inside, from the faces below them.
///
/// Each face counts +1 or -1, for the side that it shows to the top. With an
/// odd rule the sign changes nothing: the count is odd or even in both cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Rule {
    /// Inside when the count is odd.
    Odd,
    /// Inside when the count is not 0. The faces of each part must all point
    /// to the same side of it.
    NotZero,
}

impl Rule {
    #[inline]
    pub(crate) fn is_inside(self, count: i32) -> bool {
        match self {
            Self::Odd => count & 1 != 0,
            Self::NotZero => count != 0,
        }
    }
}

/// A closed mesh, ready to give points.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Filled {
    Boxes(Solid),
    Pieces(Pieces),
}

impl Filled {
    /// The triangles must be closed: each edge belongs to an even number of
    /// them. They must be between -2 and 2, and have an area.
    pub(crate) fn new(triangles: &[Triangle], rule: Rule) -> Result<Self, ShapeError> {
        let corners = triangles.as_flattened();
        let [low, high] = box_around(corners);
        let center = [0, 1, 2].map(|i| (low[i] + high[i]) / 2.0);

        let mut best: Option<Cells> = None;
        for frame in frames(center, triangles) {
            let mut cells = Cells::new(frame, triangles, rule);
            cells.refine(TRIAL_CELLS);
            let is_good = cells.total.tested < cells.total.volume / 2.0;
            if best
                .as_ref()
                .is_none_or(|b| cells.total.volume < b.total.volume)
            {
                best = Some(cells);
            }
            if is_good {
                break;
            }
        }
        let mut cells = best.ok_or(ShapeError::NoVolume)?;
        let double_areas = triangles.iter().map(|[a, b, c]| {
            let normal = cross(minus(*b, *a), minus(*c, *a));
            dot(normal, normal).sqrt()
        });
        let double_area = double_areas.sum::<f64>();
        let pieces = |cells: &Cells| {
            let Cells {
                frame,
                triangles,
                signs,
                ..
            } = cells;
            Pieces::new(frame, triangles, signs, rule, [low, high], double_area)
        };

        let mut can_be_cut = true;
        cells.refine(FIRST_LOOK_CELLS);
        if cells.cells.len() >= FIRST_LOOK_CELLS {
            let is_hopeless = Solid::new(&cells, [low, high])
                .is_none_or(|solid| solid.measure_inside() < HOPELESS);
            if is_hopeless {
                if let Some(pieces) = pieces(&cells) {
                    return pieces.map(Self::Pieces);
                }
                can_be_cut = false;
            }
        }
        cells.refine(MOST_CELLS);
        let solid = Solid::new(&cells, [low, high]).ok_or(ShapeError::NoVolume)?;
        if can_be_cut && solid.measure_inside() < FEWEST_INSIDE {
            if let Some(pieces) = pieces(&cells) {
                return pieces.map(Self::Pieces);
            }
        }
        let share = solid.share_inside().ok_or(ShapeError::NoVolume)?;
        if share * cells.total.volume <= NOISE * double_area {
            return Err(ShapeError::NoVolume);
        }
        Ok(Self::Boxes(solid))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Solid {
    frame: Frame,
    rule: Rule,
    /// The triangles seen in the frame, with corners that turn
    /// counterclockwise from the top.
    triangles: Vec<Triangle>,
    signs: Vec<i32>,
    slabs: Vec<Slab>,
    /// Share of the volume taken by each slab and the slabs before it.
    slab_limits: Vec<f64>,
    /// The triangles in each slab that needs a test.
    tests: Vec<u32>,
    low: [f64; 3],
    high: [f64; 3],
}

#[derive(Debug, Clone, PartialEq)]
struct Slab {
    low: [f64; 3],
    size: [f64; 3],
    /// The count of the faces below the slab.
    count: i32,
    /// Its part of the list of tests.
    first: usize,
    last: usize,
}

impl Solid {
    /// Returns nothing when there is no volume in the cells.
    fn new(cells: &Cells, [low, high]: [[f64; 3]; 2]) -> Option<Self> {
        let (slabs, tests) = cells.slabs();
        let mut slab_limits: Vec<_> = slabs.iter().map(Slab::volume).collect();
        if slab_limits.iter().sum::<f64>() <= 0.0 {
            return None;
        }
        to_limits(&mut slab_limits);
        Some(Self {
            frame: cells.frame.clone(),
            rule: cells.rule,
            triangles: cells.triangles.clone(),
            signs: cells.signs.clone(),
            slabs,
            slab_limits,
            tests,
            low,
            high,
        })
    }

    /// Returns a number that is not larger than the volume, and one that is not
    /// smaller. Slabs without a test are inside. The others are partly inside.
    pub(crate) fn volume_bounds(&self) -> [f64; 2] {
        self.slabs.iter().fold([0.0; 2], |[low, high], slab| {
            let volume = slab.volume();
            let is_full = slab.first == slab.last && self.rule.is_inside(slab.count);
            [low + if is_full { volume } else { 0.0 }, high + volume]
        })
    }

    /// Returns about the share of the candidates that are inside.
    pub(crate) fn measure_inside(&self) -> f64 {
        let mut random = Uniform::new(0, 0);
        let hits = (0..MEASURE_POINTS).filter(|_| self.candidate(&mut random).is_some());
        hits.count() as f64 / MEASURE_POINTS as f64
    }

    /// Tries candidates, to know about how many of them are inside. Returns
    /// nothing when they are too rare.
    fn share_inside(&self) -> Option<f64> {
        let mut random = Uniform::new(0, 0);
        let mut hits = 0;
        for tried in 1..=TRIAL_POINTS {
            hits += usize::from(self.candidate(&mut random).is_some());
            if hits == TRIAL_HITS {
                return Some(hits as f64 / tried as f64);
            }
        }
        None
    }

    /// Makes a uniform point in the boxes, and keeps it if it is inside.
    #[inline]
    pub(crate) fn candidate(&self, random: &mut Uniform) -> Option<[f64; 3]> {
        let slab = &self.slabs[pick(&self.slab_limits, random)];
        self.place(slab, [random.unit(), random.unit(), random.unit()])
    }

    /// Places a point of the unit cube in a slab, and keeps it if it is inside
    /// the solid.
    #[inline]
    fn place(&self, slab: &Slab, unit: [f64; 3]) -> Option<[f64; 3]> {
        let p = [0, 1, 2].map(|i| slab.low[i] + slab.size[i] * unit[i]);
        self.is_inside(slab, p).then(|| {
            let p = self.frame.back(p);
            // Rounding must not move a point out of the box around the mesh.
            [0, 1, 2].map(|i| p[i].clamp(self.low[i], self.high[i]))
        })
    }

    /// Returns a function that turns a point of the unit cube into a point in
    /// the boxes, and keeps it if it is inside. It is for even points.
    pub(crate) fn even_candidates(&self) -> impl Fn([f64; 3]) -> Option<[f64; 3]> + Sync + '_ {
        let middle = |s: &Slab| [0, 1, 2].map(|i| s.low[i] + s.size[i] / 2.0);
        let middles: Vec<_> = self.slabs.iter().map(middle).collect();
        let (order, limits) = even::along_curve(&middles, &self.slab_limits);
        move |[u, v, w]| {
            let (part, rest) = even::pick(&limits, u);
            self.place(&self.slabs[order[part]], [v, w, rest])
        }
    }

    /// Counts the triangles between the bottom of the slab and the point.
    #[inline]
    fn is_inside(&self, slab: &Slab, p: [f64; 3]) -> bool {
        let mut count = slab.count;
        for &i in &self.tests[slab.first..slab.last] {
            if is_above(p, self.triangles[i as usize]) {
                count += self.signs[i as usize];
            }
        }
        self.rule.is_inside(count)
    }
}

impl Slab {
    fn volume(&self) -> f64 {
        self.size[0] * self.size[1] * self.size[2]
    }
}

/// Tells if a point is exactly above a triangle, whose corners turn
/// counterclockwise from the top.
#[inline]
pub(crate) fn is_above(p: [f64; 3], triangle: Triangle) -> bool {
    surrounds(seen_from_top(triangle), [p[0], p[1]]) && height(triangle, p) > 0.0
}

/// Returns the edges of a triangle in the flat view.
#[inline]
pub(crate) fn seen_from_top([a, b, c]: Triangle) -> [[[f64; 2]; 2]; 3] {
    let [a, b, c] = [a, b, c].map(|[x, y, _]| [x, y]);
    [[a, b], [b, c], [c, a]]
}

/// A direction to look at the mesh: the last axis goes up.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Frame {
    center: [f64; 3],
    axes: [[f64; 3]; 3],
}

impl Frame {
    /// Looks along the z axis.
    #[cfg(test)]
    pub(crate) fn from_top() -> Self {
        Self {
            center: [0.0; 3],
            axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        }
    }

    fn to(&self, p: [f64; 3]) -> [f64; 3] {
        let p = minus(p, self.center);
        self.axes.map(|axis| snap(dot(axis, p)))
    }

    #[inline]
    pub(crate) fn back(&self, p: [f64; 3]) -> [f64; 3] {
        let [u, v, w] = self.axes;
        [0, 1, 2].map(|i| self.center[i] + (p[0] * u[i] + p[1] * v[i] + p[2] * w[i]))
    }
}

/// Returns the directions to try: along x, y and z, then along the sides of
/// the largest triangle. The second ones are good for thin shapes that are
/// not along the axes.
fn frames(center: [f64; 3], triangles: &[Triangle]) -> Vec<Frame> {
    let mut all = vec![[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]];
    let normal = |[a, b, c]: Triangle| cross(minus(b, a), minus(c, a));
    let square = |v| dot(v, v);
    let unit = |v: [f64; 3]| {
        let length = square(v).sqrt();
        v.map(|x| x / length)
    };
    let largest = triangles
        .iter()
        .max_by(|p, q| square(normal(**p)).total_cmp(&square(normal(**q))));
    if let Some(&[a, b, c]) = largest {
        let longest = [minus(b, a), minus(c, b), minus(a, c)]
            .into_iter()
            .fold([0.0; 3], |p, q| if square(q) > square(p) { q } else { p });
        let along = unit(longest);
        // The second round removes the rounding error of the first one. Then
        // the axes are really at right angles.
        let up = (0..2).fold(normal([a, b, c]), |up, _| {
            let slope = dot(up, along);
            unit([0, 1, 2].map(|i| up[i] - slope * along[i]))
        });
        let axes = [along, cross(up, along), up];
        if axes.iter().flatten().all(|v| v.is_finite()) {
            all.push(axes);
        }
    }
    all.iter()
        .flat_map(|[u, v, w]| [[u, v, w], [v, w, u], [w, u, v]])
        .map(|axes| Frame {
            center,
            axes: axes.map(|axis| *axis),
        })
        .collect()
}

/// A part of the flat view.
struct Cell {
    low: [f64; 2],
    high: [f64; 2],
    parts: Vec<Part>,
}

/// A triangle in a cell, and the heights that it reaches there.
#[derive(Clone, Copy)]
pub(crate) struct Part {
    pub(crate) triangle: u32,
    pub(crate) low: f64,
    pub(crate) high: f64,
}

/// A slab of a cell, and the parts in it.
struct Layer {
    low: f64,
    high: f64,
    /// The count of the faces below the layer.
    count: i32,
    parts: std::ops::Range<usize>,
}

/// What the slabs of some cells cost.
#[derive(Clone, Copy, Default)]
struct Amount {
    /// The volume of the slabs, and of those that need a test.
    volume: f64,
    tested: f64,
    /// The mean number of tests for a point, times the volume.
    work: f64,
}

impl Amount {
    fn add(&mut self, other: &Self, sign: f64) {
        self.volume += sign * other.volume;
        self.tested += sign * other.tested;
        self.work += sign * other.work;
    }
}

/// The cells that wait to be cut. The one with the most work is the first.
struct Waiting {
    work: f64,
    cell: usize,
}

impl Ord for Waiting {
    fn cmp(&self, other: &Self) -> Ordering {
        let by_work = self.work.total_cmp(&other.work);
        by_work.then(other.cell.cmp(&self.cell))
    }
}

impl PartialOrd for Waiting {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Waiting {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Waiting {}

struct Cells {
    frame: Frame,
    rule: Rule,
    /// The triangles seen in the frame. Seen from the top, their corners turn
    /// counterclockwise.
    triangles: Vec<Triangle>,
    /// What each triangle adds to the count: -1 if its corners were turned the
    /// other way, and 1 if not.
    signs: Vec<i32>,
    /// The lowest and highest coordinates of each triangle.
    boxes: Vec<[[f64; 3]; 2]>,
    /// Vertical triangles. Seen from the top they have no area, so points
    /// are never above or below them.
    is_vertical: Vec<bool>,
    cells: Vec<Cell>,
    amounts: Vec<Amount>,
    waiting: BinaryHeap<Waiting>,
    /// The sum of the amounts, and its work when it was last counted.
    total: Amount,
    counted: f64,
    /// Triangles that were placed in cells until now.
    placed: usize,
}

impl Cells {
    fn new(frame: Frame, triangles: &[Triangle], rule: Rule) -> Self {
        let mut signs = Vec::with_capacity(triangles.len());
        let mut is_vertical = Vec::with_capacity(triangles.len());
        let triangles: Vec<_> = triangles
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|p| frame.to(p));
                let area = turn([a, b, c].map(|[x, y, _]| [x, y]));
                is_vertical.push(area == 0.0);
                signs.push(if area < 0.0 { -1 } else { 1 });
                if area < 0.0 {
                    [a, c, b]
                } else {
                    [a, b, c]
                }
            })
            .collect();
        let boxes: Vec<_> = triangles.iter().map(|t| box_around(t)).collect();
        let [low, high] = box_around(boxes.as_flattened());
        let (low, high) = ([low[0], low[1]], [high[0], high[1]]);
        let parts = (0..triangles.len() as u32)
            .filter_map(|i| place(i, &triangles[i as usize], &boxes[i as usize], low, high))
            .collect();
        let mut cells = Self {
            frame,
            rule,
            triangles,
            signs,
            boxes,
            is_vertical,
            cells: Vec::new(),
            amounts: Vec::new(),
            waiting: BinaryHeap::new(),
            total: Amount::default(),
            counted: f64::INFINITY,
            placed: 0,
        };
        let all = cells.measure(Cell { low, high, parts });
        cells.add(all);
        cells
    }

    /// Cuts cells in two, until few points need a test.
    fn refine(&mut self, most_cells: usize) {
        let most_work = LEAST_WORK.max(WORK_PER_FACE * self.triangles.len());
        while self.total.work > self.total.volume
            && self.cells.len() < most_cells
            && self.placed < most_work
        {
            let Some(Waiting { cell, .. }) = self.waiting.pop() else {
                return;
            };
            // Try to cut each of the two sides, and keep the better cut. With
            // many triangles this is slow, so cut only the longest side.
            let Cell { low, high, parts } = &self.cells[cell];
            let longest = usize::from(high[1] - low[1] > high[0] - low[0]);
            let is_large = parts.len() > 1000;
            let best = [longest, 1 - longest]
                .into_iter()
                .take(if is_large { 1 } else { 2 })
                .filter_map(|axis| self.cut(&self.cells[cell], axis))
                .min_by(|p, q| (p[0].1.work + p[1].1.work).total_cmp(&(q[0].1.work + q[1].1.work)));
            self.placed += self.cells[cell].parts.len() * if is_large { 2 } else { 4 };
            // Without a cut, the cell is as small as a cell can be.
            let Some([first, second]) = best else {
                continue;
            };
            // The first half takes the place of the old cell.
            self.total.add(&self.amounts[cell], -1.0);
            let (first, amount) = first;
            self.cells[cell] = first;
            self.amounts[cell] = amount;
            self.total.add(&amount, 1.0);
            self.waiting.push(Waiting {
                work: amount.work,
                cell,
            });
            self.add(second);
            // After many subtractions, a small sum is only rounding errors.
            if self.total.work < self.counted / 1000.0 {
                self.total = Amount::default();
                for amount in &self.amounts {
                    self.total.add(amount, 1.0);
                }
                self.counted = self.total.work;
            }
        }
    }

    fn add(&mut self, (cell, amount): (Cell, Amount)) {
        self.waiting.push(Waiting {
            work: amount.work,
            cell: self.cells.len(),
        });
        self.total.add(&amount, 1.0);
        self.amounts.push(amount);
        self.cells.push(cell);
    }

    /// Cuts a cell near its middle. A corner of the mesh is a good place,
    /// because walls often start there.
    fn cut(&self, cell: &Cell, axis: usize) -> Option<[(Cell, Amount); 2]> {
        let (low, high) = (cell.low[axis], cell.high[axis]);
        let middle = low + (high - low) / 2.0;
        let mut place_of_cut = middle;
        let mut distance = (high - low) / 4.0;
        for part in &cell.parts {
            for corner in &self.triangles[part.triangle as usize] {
                let to_middle = (corner[axis] - middle).abs();
                if to_middle < distance {
                    (place_of_cut, distance) = (corner[axis], to_middle);
                }
            }
        }
        if !(low < place_of_cut && place_of_cut < high) {
            return None;
        }
        let half = |low: [f64; 2], high: [f64; 2]| {
            let place = |part: &Part| {
                let i = part.triangle as usize;
                place(part.triangle, &self.triangles[i], &self.boxes[i], low, high)
            };
            let parts = cell.parts.iter().filter_map(place).collect();
            self.measure(Cell { low, high, parts })
        };
        let mut end_of_first = cell.high;
        end_of_first[axis] = place_of_cut;
        let mut start_of_second = cell.low;
        start_of_second[axis] = place_of_cut;
        Some([
            half(cell.low, end_of_first),
            half(start_of_second, cell.high),
        ])
    }

    /// Sorts the parts of a cell, and computes the volumes of its slabs.
    fn measure(&self, mut cell: Cell) -> (Cell, Amount) {
        // The parts are almost sorted, and the stable sort is faster then.
        cell.parts.sort_by(|p, q| p.low.total_cmp(&q.low));
        let area = (cell.high[0] - cell.low[0]) * (cell.high[1] - cell.low[1]);
        let mut amount = Amount::default();
        self.for_each_layer(&cell, |layer| {
            let volume = area * (layer.high - layer.low);
            amount.volume += volume;
            if !layer.parts.is_empty() {
                amount.tested += volume;
                // A refused point costs about as much as a few tests.
                amount.work += volume * (layer.parts.len() + 8) as f64;
            }
        });
        (cell, amount)
    }

    /// Finds the slabs of a cell that can hold points of the solid, from the
    /// bottom to the top.
    fn for_each_layer(&self, cell: &Cell, mut found: impl FnMut(Layer)) {
        let center = [0, 1].map(|i| cell.low[i] + (cell.high[i] - cell.low[i]) / 2.0);
        let mut count = 0;
        let mut bottom = 0.0;
        let mut first = 0;
        while first < cell.parts.len() {
            // Triangles that reach common heights are in the same slab.
            let low = cell.parts[first].low;
            let mut high = cell.parts[first].high;
            let mut last = first + 1;
            while last < cell.parts.len() && cell.parts[last].low <= high {
                high = high.max(cell.parts[last].high);
                last += 1;
            }
            if self.rule.is_inside(count) && low > bottom {
                found(Layer {
                    low: bottom,
                    high: low,
                    count,
                    parts: 0..0,
                });
            }
            if high > low {
                found(Layer {
                    low,
                    high,
                    count,
                    parts: first..last,
                });
            }
            // Between two slabs with faces, no face is in the way. So one
            // vertical line tells the answer for the whole cell.
            for part in &cell.parts[first..last] {
                let triangle = self.triangles[part.triangle as usize];
                if surrounds(seen_from_top(triangle), center) {
                    count += self.signs[part.triangle as usize];
                }
            }
            bottom = high;
            first = last;
        }
    }

    /// Returns all the slabs, and the list of triangles to test.
    fn slabs(&self) -> (Vec<Slab>, Vec<u32>) {
        let mut slabs = Vec::new();
        let mut tests = Vec::new();
        for cell in &self.cells {
            self.for_each_layer(cell, |layer| {
                let first = tests.len();
                let triangles = cell.parts[layer.parts].iter().map(|part| part.triangle);
                tests.extend(triangles.filter(|i| !self.is_vertical[*i as usize]));
                let low = [cell.low[0], cell.low[1], layer.low];
                let high = [cell.high[0], cell.high[1], layer.high];
                slabs.push(Slab {
                    low,
                    size: minus(high, low),
                    count: layer.count,
                    first,
                    last: tests.len(),
                });
            });
        }
        (slabs, tests)
    }
}

/// Returns the lowest and highest coordinates of points.
pub(crate) fn box_around(points: &[[f64; 3]]) -> [[f64; 3]; 2] {
    let start = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
    points.iter().fold(start, |[low, high], p| {
        [
            [0, 1, 2].map(|i| low[i].min(p[i])),
            [0, 1, 2].map(|i| high[i].max(p[i])),
        ]
    })
}

/// Finds the heights that a triangle reaches in a cell. Returns nothing when
/// it is not in the cell, or only touches its sides.
pub(crate) fn place(
    number: u32,
    triangle: &Triangle,
    [start, end]: &[[f64; 3]; 2],
    low: [f64; 2],
    high: [f64; 2],
) -> Option<Part> {
    let part = |low, high| Part {
        triangle: number,
        low,
        high,
    };
    if (0..2).any(|i| end[i] <= low[i] || start[i] >= high[i]) {
        return None;
    }
    let (bottom, top) = (start[2], end[2]);
    if bottom == top || (0..2).all(|i| low[i] <= start[i] && end[i] <= high[i]) {
        // A level triangle has the same height everywhere. Near a corner of
        // the cell, it is placed even if it does not reach the cell.
        return Some(part(bottom, top));
    }

    // Cut the triangle along the 4 sides. Each side adds at most 1 corner.
    let mut points = [[0.0; 3]; 8];
    points[..3].copy_from_slice(triangle);
    let mut count = 3;
    for axis in 0..2 {
        for (side, sign) in [(low[axis], 1.0), (high[axis], -1.0)] {
            let mut kept = [[0.0; 3]; 8];
            let mut size = 0;
            let is_in = |p: [f64; 3]| (p[axis] - side) * sign >= 0.0;
            for i in 0..count {
                let (from, to) = (points[i], points[(i + 1) % count]);
                if is_in(from) {
                    kept[size] = from;
                    size += 1;
                }
                if is_in(from) != is_in(to) {
                    let share = (side - from[axis]) / (to[axis] - from[axis]);
                    kept[size] = [0, 1, 2].map(|k| from[k] + share * (to[k] - from[k]));
                    kept[size][axis] = side;
                    size += 1;
                }
            }
            if size == 0 {
                return None;
            }
            (points, count) = (kept, size);
        }
    }
    let [cut_start, cut_end] = box_around(&points[..count]);
    Some(part(
        (cut_start[2] - ROUNDING).max(bottom),
        (cut_end[2] + ROUNDING).min(top),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hull::convex_hull;

    fn hull(points: &[[f64; 3]]) -> Vec<Triangle> {
        let triangles = convex_hull(points).unwrap_or_default();
        triangles.iter().map(|t| t.map(|i| points[i])).collect()
    }

    fn cuboid(low: [f64; 3], high: [f64; 3]) -> Vec<Triangle> {
        let corner = |i: usize| [0, 1, 2].map(|k| if i >> k & 1 == 0 { low[k] } else { high[k] });
        hull(&(0..8).map(corner).collect::<Vec<_>>())
    }

    fn boxes(triangles: &[Triangle], rule: Rule) -> Solid {
        match Filled::new(triangles, rule).unwrap() {
            Filled::Boxes(solid) => solid,
            Filled::Pieces(_) => panic!("these solids are not thin"),
        }
    }

    /// Looks for a point in the slabs. It also checks that the slabs do not
    /// overlap.
    fn holds(solid: &Solid, p: [f64; 3]) -> bool {
        let is_in = |s: &&Slab| (0..3).all(|i| s.low[i] < p[i] && p[i] < s.low[i] + s.size[i]);
        let slabs: Vec<_> = solid.slabs.iter().filter(is_in).collect();
        assert!(slabs.len() < 2, "{p:?} is in {} slabs", slabs.len());
        slabs.iter().any(|slab| solid.is_inside(slab, p))
    }

    /// The slabs must give the same answer as a test with all the triangles.
    #[test]
    fn slabs_give_the_same_answer_as_all_the_triangles() {
        let mut random = Uniform::new(1, 0);
        let mut inside = 0;
        for round in 0..12 {
            // Parts can overlap, touch, or be inside each other. In half of
            // the rounds, the corners are on a small grid.
            let triangles: Vec<_> = (0..1 + round % 4)
                .flat_map(|_| {
                    let points: Vec<_> = (0..20)
                        .map(|_| {
                            [0, 1, 2].map(|_| {
                                let value = random.range(-1.0, 1.0);
                                if round % 2 == 0 {
                                    (4.0 * value).round() / 4.0
                                } else {
                                    value
                                }
                            })
                        })
                        .collect();
                    hull(&points)
                })
                .collect();
            let solid = boxes(&triangles, Rule::Odd);
            for _ in 0..80 {
                let p = [0, 1, 2].map(|_| random.range(-1.0, 1.0));
                let above = solid.triangles.iter().filter(|t| {
                    let turned = turn(t.map(|[x, y, _]| [x, y])) != 0.0;
                    turned && is_above(p, **t)
                });
                let expected = above.count() % 2 == 1;
                assert_eq!(holds(&solid, p), expected, "round {round}: {p:?}");
                inside += usize::from(expected);
            }
        }
        assert!(inside > 150, "only {inside} points inside");
    }

    /// Vertical lines through these points often hit an edge or a corner.
    #[test]
    fn lines_can_hit_edges_and_corners() {
        // Four cubes in a ring around a hole, and one cube on top.
        let places = [[0, 0, 0], [1, 1, 0], [2, 0, 0], [1, -1, 0], [0, 0, 1]];
        let triangles: Vec<_> = places
            .iter()
            .flat_map(|p| cuboid(p.map(f64::from), p.map(|v| f64::from(v + 1))))
            .collect();
        for i in 0..12 {
            for j in 0..16 {
                for k in 0..8 {
                    // The heights are never on a face.
                    let p = [i, j - 5, k].map(|v| f64::from(v) / 4.0);
                    let p = [p[0], p[1], p[2] + 0.125];
                    let above = triangles.iter().filter(|t| {
                        let [a, b, c] = **t;
                        let area = turn([a, b, c].map(|[x, y, _]| [x, y]));
                        is_above(p, if area < 0.0 { [a, c, b] } else { **t })
                    });
                    // A line on the side of two cubes belongs to one of them.
                    let cube = p.map(|v| v.floor() as i32);
                    assert_eq!(above.count() % 2 == 1, places.contains(&cube), "{p:?}");
                }
            }
        }
    }

    #[test]
    fn boxes_along_the_axes_need_no_test() {
        let mut triangles = cuboid([-1.0; 3], [1.0; 3]);
        triangles.extend(cuboid([-0.3, -0.2, -0.1], [0.4, 0.5, 0.6]));
        let solid = boxes(&triangles, Rule::Odd);
        assert!(solid
            .slabs
            .iter()
            .all(|slab| Rule::Odd.is_inside(slab.count)));
        assert!(solid.tests.is_empty());
        let total: f64 = solid.slabs.iter().map(Slab::volume).sum();
        assert!((total - (8.0 - 0.343)).abs() < 1e-12);
    }
}
