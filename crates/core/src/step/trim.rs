//! The part of a surface that is inside the borders of a face.
//!
//! The borders are drawn in the two coordinates `s` and `t` of the surface.
//! They are cut into pieces that only go one way in `s` and one way in `t`. To
//! test a place, count the pieces above it: each one changes between inside
//! and outside. The answer is exact, up to rounding, because the border point
//! above the place is found on the curve itself.

use super::{
    curve::Edge,
    poly::{solve, top},
    surface::{Kind, Surface},
};
use crate::math::length;

/// Differences below this are rounding, for a turn and for a size of 1.
const ROUNDING: f64 = 1e-13;

/// A part of a border that goes only one way.
#[derive(Clone, Debug)]
struct Piece {
    edge: u32,
    /// The shares of the edge at the two ends.
    shares: [f64; 2],
    /// `s` at the two ends, in order.
    s: [f64; 2],
    /// The lowest and the highest `t`.
    t: [f64; 2],
    /// Tells if the border goes from the first end to the second one.
    is_forward: bool,
    /// Tells if `t` grows from the first end to the second one.
    rises: bool,
}

/// A place on a border. When a coordinate is a turn, the full turns are
/// apart, so the same corner always gives the same numbers.
#[derive(Clone, Copy, Debug)]
struct Place {
    share: f64,
    s: f64,
    t: f64,
    full_s: f64,
    full_t: f64,
}

impl Place {
    fn whole(&self) -> [f64; 2] {
        [self.s + self.full_s, self.t + self.full_t]
    }
}

#[derive(Clone, Debug)]
pub(super) struct Trim {
    surface: Surface,
    edges: Vec<Edge>,
    pieces: Vec<Piece>,
    /// Between the two numbers of each pair, the place at the top changes
    /// between inside and outside.
    top_changes: Vec<[f64; 2]>,
    top_is_inside: bool,
    /// The lowest and the highest coordinates.
    pub range: [[f64; 2]; 2],
}

/// Why the borders of a face could not be used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum TrimError {
    /// The face has no end.
    Open,
    /// The borders do not go around the face.
    Unclear,
}

/// One border: its edges, and for each one if the border follows it from its
/// start to its end. The face is on the left, seen from the side of the
/// normal of the surface.
pub(super) type Loop = Vec<(Edge, bool)>;

impl Trim {
    pub fn new(surface: Surface, loops: Vec<Loop>) -> Result<Self, TrimError> {
        let mut trim = Self {
            surface,
            edges: Vec::new(),
            pieces: Vec::new(),
            top_changes: Vec::new(),
            top_is_inside: false,
            range: [[0.0, 1.0]; 2],
        };
        for border in loops {
            trim.add_loop(border)?;
        }
        trim.set_range()?;
        trim.set_top()?;
        Ok(trim)
    }

    /// The size of a full turn of `s` or `t`, or 0 when it is not a turn.
    fn turns(&self) -> [f64; 2] {
        [self.surface.s_turns(), self.surface.t_turns()].map(|turns| f64::from(u8::from(turns)))
    }

    /// Returns the coordinates of a point, or only `t` when the point is at
    /// the pole of a sphere or at the tip of a cone.
    fn coordinates(&self, p: [f64; 3]) -> (Option<f64>, f64) {
        let local = self.surface.frame.to_local(p);
        let [s, t] = self.surface.coordinates(local);
        let has_s = match self.surface.kind {
            Kind::Sphere { radius } => length([local[0], local[1]]) > 1e-7 * radius,
            Kind::Cone { radius, .. } => {
                length([local[0], local[1]]) > 1e-7 * radius.max(local[2].abs())
            }
            _ => true,
        };
        (has_s.then_some(s), t)
    }

    fn place(&self, edge: &Edge, share: f64) -> (Option<f64>, f64) {
        // Two edges that meet must have the same corner.
        let [start, end] = edge.corners();
        let p = if share == 0.0 {
            start
        } else if share == 1.0 {
            end
        } else {
            edge.at(share)
        };
        self.coordinates(p)
    }

    /// Adds full turns, so that a place is close to the one before it.
    fn lift(&self, share: f64, [s, t]: [f64; 2], before: Option<&Place>) -> Place {
        let [turn_s, turn_t] = self.turns();
        let [near_s, near_t] = before.map_or([s, t], Place::whole);
        Place {
            share,
            s,
            t,
            full_s: turn_s * (near_s - s).round(),
            full_t: turn_t * (near_t - t).round(),
        }
    }

    fn add_loop(&mut self, border: Loop) -> Result<(), TrimError> {
        // Where the border arrives at a pole, and where it leaves it.
        let mut runs: Vec<[Place; 2]> = Vec::new();
        for (edge, is_forward) in border {
            let mut paths = self.runs(&edge)?;
            if !is_forward {
                paths.reverse();
            }
            for run in paths {
                let mut ends = [run[0], run[run.len() - 1]];
                if !is_forward {
                    ends.reverse();
                }
                runs.push(ends);
                self.add_pieces(&edge, &run, is_forward);
            }
            self.edges.push(edge);
        }
        // At the highest pole of a sphere, all the values of `s` are the same
        // place. The border goes from one to the other one there.
        if let Kind::Sphere { .. } = self.surface.kind {
            for (i, [_, end]) in runs.iter().enumerate() {
                let [start, _] = runs[(i + 1) % runs.len()];
                let way = start.s - end.s;
                let way = way - way.round();
                let is_top = end.t > 0.0 && start.t > 0.0;
                if is_top && way.abs() > 1e-9 && self.is_near_pole(end) && self.is_near_pole(&start)
                {
                    self.add_top_change(end.s, end.s + way);
                }
            }
        }
        Ok(())
    }

    fn is_near_pole(&self, place: &Place) -> bool {
        let Kind::Sphere { radius } = self.surface.kind else {
            return false;
        };
        place.t.abs() >= radius * (1.0 - 1e-6)
    }

    fn add_top_change(&mut self, from: f64, to: f64) {
        let (low, high) = (from.min(to), from.max(to));
        let start = low - low.floor();
        let end = start + (high - low);
        if end <= 1.0 {
            self.top_changes.push([start, end]);
        } else {
            self.top_changes.push([start, 1.0]);
            self.top_changes.push([0.0, end - 1.0]);
        }
    }

    /// Follows an edge from its start to its end. The path stops at a pole,
    /// and a new one starts there.
    fn runs(&self, edge: &Edge) -> Result<Vec<Vec<Place>>, TrimError> {
        let is_flat_line = edge.is_line() && matches!(self.surface.kind, Kind::Plane);
        let steps = if is_flat_line { 1 } else { edge.steps() };
        let mut runs: Vec<Vec<Place>> = Vec::new();
        let mut run: Vec<Place> = Vec::new();
        // The poles have no `s`. Use the one of a place that is very close.
        let close = |runs: &mut Vec<Vec<Place>>, run: &mut Vec<Place>, share: f64, toward: f64| {
            if let Some(last) = run.last().copied() {
                if let Some((near, place)) = self.beside_pole(edge, share, toward) {
                    run.push(self.lift(near, place, Some(&last)));
                }
                runs.push(std::mem::take(run));
            }
        };
        let mut waiting: Vec<f64> = (0..=steps).rev().map(|i| i as f64 / steps as f64).collect();
        let mut last_share = 0.0;
        while let Some(share) = waiting.pop() {
            let (s, t) = self.place(edge, share);
            let Some(s) = s else {
                close(&mut runs, &mut run, share, last_share);
                // Start again just after the pole.
                let next = waiting.last();
                let start = next.and_then(|next| self.beside_pole(edge, share, *next));
                run.extend(start.map(|(near, place)| self.lift(near, place, None)));
                last_share = share;
                continue;
            };
            let place = self.lift(share, [s, t], run.last());
            if let Some(last) = run.last() {
                let [turn_s, turn_t] = self.turns();
                let [a, b] = [last.whole(), place.whole()];
                let jump = (turn_s * (b[0] - a[0]))
                    .abs()
                    .max(turn_t * (b[1] - a[1]).abs());
                if jump > 0.13 {
                    let middle = last.share + (share - last.share) / 2.0;
                    if share - last.share > 1e-9 {
                        waiting.push(share);
                        waiting.push(middle);
                        continue;
                    }
                    // The edge goes over the pole without a stop.
                    if !matches!(self.surface.kind, Kind::Sphere { .. } | Kind::Cone { .. }) {
                        return Err(TrimError::Unclear);
                    }
                    runs.push(std::mem::take(&mut run));
                    run.push(self.lift(share, [s, t], None));
                    last_share = share;
                    continue;
                }
            }
            run.push(place);
            last_share = share;
        }
        if run.len() > 1 {
            runs.push(run);
        }
        let mut runs: Vec<_> = runs.into_iter().filter(|run| run.len() > 1).collect();
        if !is_flat_line {
            for run in &mut runs {
                for axis in [0, 1] {
                    *run = self.with_turning_places(edge, run, axis);
                }
            }
        }
        Ok(runs)
    }

    /// Goes a little away from a pole, to the first place that has an `s`.
    fn beside_pole(&self, edge: &Edge, pole: f64, toward: f64) -> Option<(f64, [f64; 2])> {
        (0..=20).rev().find_map(|i| {
            let share = pole + (toward - pole) / f64::from(1 << i);
            let (s, t) = self.place(edge, share);
            Some((share, [s?, t]))
        })
    }

    /// The place at a share of an edge, close to a known one.
    fn near(&self, edge: &Edge, share: f64, known: &Place) -> Option<Place> {
        let (s, t) = self.place(edge, share);
        Some(self.lift(share, [s?, t], Some(known)))
    }

    /// Adds the places where a coordinate stops growing or stops falling.
    fn with_turning_places(&self, edge: &Edge, run: &[Place], axis: usize) -> Vec<Place> {
        let size = run
            .iter()
            .fold(1e-300f64, |max, p| max.max(p.whole()[axis].abs()));
        let limit = ROUNDING * size;
        // Two places at the same height can be on both sides of a top. Add the
        // middle, so that the top is between two lower places.
        let mut fine = vec![run[0]];
        for pair in run.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            if (b.whole()[axis] - a.whole()[axis]).abs() <= limit {
                let share = a.share + (b.share - a.share) / 2.0;
                let middle = self.near(edge, share, &a);
                let away = |p: &Place| (p.whole()[axis] - a.whole()[axis]).abs() > limit;
                fine.extend(middle.filter(away));
            }
            fine.push(b);
        }
        let run = &fine;
        let mut all = vec![run[0]];
        for i in 1..run.len() {
            if i + 1 < run.len() {
                let [a, b, c] = [run[i - 1], run[i], run[i + 1]].map(|p| p.whole()[axis]);
                let (before, after) = (b - a, c - b);
                if before.abs() > limit && after.abs() > limit && (before < 0.0) != (after < 0.0) {
                    let sign = if before > 0.0 { 1.0 } else { -1.0 };
                    let value = |share: f64| {
                        self.near(edge, share, &run[i])
                            .map_or(f64::NEG_INFINITY, |p| sign * p.whole()[axis])
                    };
                    let share = top(run[i - 1].share, run[i + 1].share, value);
                    let place = self.near(edge, share, &run[i]);
                    if let Some(place) = place.filter(|p| p.share != run[i].share) {
                        if share < run[i].share {
                            all.extend([place, run[i]]);
                        } else {
                            all.extend([run[i], place]);
                        }
                        continue;
                    }
                }
            }
            all.push(run[i]);
        }
        all
    }

    /// Cuts a path where a turn starts again at 0, and keeps the pieces.
    fn add_pieces(&mut self, edge: &Edge, run: &[Place], is_forward: bool) {
        let index = self.edges.len() as u32;
        let mut found = Vec::new();
        for pair in run.windows(2) {
            let mut from = pair[0];
            let end = pair[1];
            // At most one cut for `s` and one for `t`, in any order.
            for _ in 0..3 {
                let cut = [0, 1].into_iter().filter_map(|axis| {
                    let (full, to) = if axis == 0 {
                        (from.full_s, end.full_s)
                    } else {
                        (from.full_t, end.full_t)
                    };
                    (full != to).then(|| self.cut(edge, &from, &end, axis, full.max(to)))
                });
                let first = cut.min_by(|a, b| a[0].share.total_cmp(&b[0].share));
                let Some([before, after]) = first else { break };
                found.push([from, before]);
                if before.t != after.t {
                    // It leaves the torus drawing at the top, or it comes in.
                    let s = before.s.min(1.0);
                    self.top_changes.push([s, 1.0]);
                }
                from = after;
            }
            found.push([from, end]);
        }
        for [a, b] in found {
            let is_ordered = a.s <= b.s;
            let [first, second] = if is_ordered { [a, b] } else { [b, a] };
            self.pieces.push(Piece {
                edge: index,
                shares: [first.share, second.share],
                s: [first.s, second.s],
                t: [first.t.min(second.t), first.t.max(second.t)],
                is_forward: is_forward == is_ordered,
                rises: first.t <= second.t,
            });
        }
    }

    /// Finds where a coordinate has a whole value, and returns the place
    /// before it and after it. Only the full turns are different.
    fn cut(&self, edge: &Edge, from: &Place, to: &Place, axis: usize, whole: f64) -> [Place; 2] {
        let [a, b] = [from.whole()[axis], to.whole()[axis]];
        let away = |share: f64| {
            let place = self.near(edge, share, from).unwrap_or(*from);
            place.whole()[axis] - whole
        };
        let share = if (a < whole) == (b < whole) {
            // Rounding: one of the ends is at the cut.
            if (a - whole).abs() < (b - whole).abs() {
                from.share
            } else {
                to.share
            }
        } else {
            solve(from.share, to.share, away)
        };
        let other = 1 - axis;
        let full = if axis == 0 { from.full_t } else { from.full_s };
        let value = self.near(edge, share, from).unwrap_or(*from).whole()[other] - full;
        let value = if self.turns()[other] == 1.0 {
            value.clamp(0.0, 1.0)
        } else {
            value
        };
        let grows = b > a;
        let make = |is_before: bool| {
            let at_end = is_before == grows;
            let edge_value = if at_end { 1.0 } else { 0.0 };
            let turn = if at_end { whole - 1.0 } else { whole };
            if axis == 0 {
                Place {
                    share,
                    s: edge_value,
                    t: value,
                    full_s: turn,
                    full_t: full,
                }
            } else {
                Place {
                    share,
                    s: value,
                    t: edge_value,
                    full_s: full,
                    full_t: turn,
                }
            }
        };
        [make(true), make(false)]
    }

    fn set_range(&mut self) -> Result<(), TrimError> {
        if self.pieces.is_empty() {
            return match self.surface.kind {
                Kind::Sphere { radius } => {
                    self.range = [[0.0, 1.0], [-radius, radius]];
                    Ok(())
                }
                Kind::Torus { .. } => Ok(()),
                _ => Err(TrimError::Open),
            };
        }
        let around = |values: fn(&Piece) -> [f64; 2]| {
            self.pieces
                .iter()
                .map(values)
                .fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], v| {
                    [low.min(v[0]), high.max(v[1])]
                })
        };
        let mut range = [around(|p| p.s), around(|p| p.t)];
        if self.surface.s_turns() {
            range[0] = [0.0, 1.0];
        }
        match self.surface.kind {
            Kind::Sphere { radius } => range[1] = [-radius, radius],
            Kind::Torus { .. } => range[1] = [0.0, 1.0],
            Kind::Cone { radius, sin, cos } => {
                // The tip can be a part of the face without a border there.
                let tip = -radius * cos / sin;
                range[1][0] = range[1][0].max(tip);
                self.range = range;
                let below = range[1][0] - 1e-6 * (range[1][1] - range[1][0]);
                let middle =
                    (0..64).filter(|i| self.contains([(f64::from(*i) + 0.5) / 64.0, below]));
                if below > tip && middle.count() > 32 {
                    range[1][0] = tip;
                }
            }
            _ => {}
        }
        self.range = range;
        Ok(())
    }

    /// Finds if the top of a sphere or of a torus is inside. The borders tell
    /// it: the face is on their left.
    fn set_top(&mut self) -> Result<(), TrimError> {
        if !matches!(self.surface.kind, Kind::Sphere { .. } | Kind::Torus { .. }) {
            return Ok(());
        }
        if self.pieces.is_empty() {
            self.top_is_inside = true;
            return Ok(());
        }
        let size_t = self.range[1][1] - self.range[1][0];
        let (mut yes, mut no) = (0.0, 0.0);
        for piece in &self.pieces {
            let ds = piece.s[1] - piece.s[0];
            let dt = (piece.t[1] - piece.t[0]) / size_t * if piece.rises { 1.0 } else { -1.0 };
            let size = length([ds, dt]);
            if size < 1e-9 {
                continue;
            }
            let share = (piece.shares[0] + piece.shares[1]) / 2.0;
            let (Some(s), t) = self.place(&self.edges[piece.edge as usize], share) else {
                continue;
            };
            let sign = if piece.is_forward { 1.0 } else { -1.0 };
            let step = 1e-6 * sign / size;
            let left = [s - step * dt, t + step * ds * size_t];
            let right = [s + step * dt, t - step * ds * size_t];
            let is_torus = self.surface.t_turns();
            let [low, high] = self.range[1];
            let is_in_range = |t: f64| is_torus || (low < t && t < high);
            if !is_in_range(left[1]) || !is_in_range(right[1]) {
                continue;
            }
            let around = |v: f64| v - v.floor();
            let [left, right] =
                [left, right].map(|[s, t]| [around(s), if is_torus { around(t) } else { t }]);
            match (self.contains(left), self.contains(right)) {
                (true, false) => yes += size,
                (false, true) => no += size,
                _ => {}
            }
        }
        let (most, least) = (f64::max(yes, no), f64::min(yes, no));
        // Until now `top_is_inside` is false, so "yes" agrees with it. A border
        // with the face on both sides ends nothing: then it is a whole sphere
        // or a whole torus.
        self.top_is_inside = no > yes || most == 0.0;
        if least <= 0.1 * most {
            Ok(())
        } else {
            Err(TrimError::Unclear)
        }
    }

    /// Tells if a place is inside the borders.
    pub fn contains(&self, place: [f64; 2]) -> bool {
        self.test(self.pieces.iter(), place)
    }

    /// Like [`Trim::contains`], but only with the pieces of a list.
    pub fn contains_with(&self, pieces: &[u32], place: [f64; 2]) -> bool {
        self.test(pieces.iter().map(|i| &self.pieces[*i as usize]), place)
    }

    fn test<'a>(&self, pieces: impl Iterator<Item = &'a Piece>, [s, t]: [f64; 2]) -> bool {
        let mut inside = self.top_is_inside;
        for [low, high] in &self.top_changes {
            inside ^= *low <= s && s < *high;
        }
        for piece in pieces {
            if piece.s[0] <= s && s < piece.s[1] && t < piece.t[1] {
                inside ^= t < piece.t[0] || t < self.height(piece, s);
            }
        }
        inside
    }

    /// The `t` of a piece at a value of `s`.
    fn height(&self, piece: &Piece, s: f64) -> f64 {
        let edge = &self.edges[piece.edge as usize];
        let [turn_s, turn_t] = self.turns();
        let [low, high] = piece.s;
        let middle = low + (high - low) / 2.0;
        let away = |share: f64| {
            let (found, _) = self.place(edge, share);
            let found = found.unwrap_or(s);
            found - turn_s * (found - middle).round() - s
        };
        let [a, b] = piece.shares;
        // At the ends, a tiny gap between two edges can give the same sign.
        let (fa, fb) = (away(a), away(b));
        let share = if fa >= 0.0 {
            a
        } else if fb <= 0.0 {
            b
        } else {
            solve(a, b, away)
        };
        let (_, t) = self.place(edge, share);
        let middle = piece.t[0] + (piece.t[1] - piece.t[0]) / 2.0;
        (t - turn_t * (t - middle).round()).clamp(piece.t[0], piece.t[1])
    }

    /// Finds the pieces that matter for a cell: the ones that go through it or
    /// above it. The second answer tells if a border goes through the cell.
    pub fn pieces_for(&self, known: Option<&[u32]>, cell: [[f64; 2]; 2]) -> (Vec<u32>, bool) {
        let [s, t] = cell;
        let [margin_s, margin_t] = self
            .range
            .map(|[low, high]| 1e-12 * (high - low + low.abs().max(high.abs())));
        let mut is_cut = false;
        let mut found = Vec::new();
        let mut look = |i: u32| {
            let piece = &self.pieces[i as usize];
            let is_near = piece.s[0] - margin_s <= s[1]
                && s[0] <= piece.s[1] + margin_s
                && t[0] <= piece.t[1] + margin_t;
            if is_near {
                found.push(i);
                is_cut |= piece.t[0] - margin_t <= t[1];
            }
        };
        match known {
            Some(list) => list.iter().copied().for_each(&mut look),
            None => (0..self.pieces.len() as u32).for_each(&mut look),
        }
        (found, is_cut)
    }
}

#[cfg(test)]
impl Trim {
    /// The area between `t = 0` and a height, for one unit of `s`.
    fn below(&self, t: f64) -> f64 {
        use std::f64::consts::TAU;
        match self.surface.kind {
            Kind::Plane => t,
            Kind::Cylinder { radius } | Kind::Sphere { radius } => TAU * radius * t,
            Kind::Cone { radius, sin, cos } => TAU / cos * (radius + t * sin / cos / 2.0) * t,
            Kind::Torus { major, minor } => {
                TAU * minor * (TAU * major * t + minor * (TAU * t).sin())
            }
        }
    }

    /// The area of the face, from its borders (Green's theorem). It uses no
    /// patches and no random numbers.
    pub fn size(&self) -> f64 {
        const STEPS: usize = 200;
        let [turn_s, turn_t] = self.turns();
        let mut size = 0.0;
        for piece in &self.pieces {
            let edge = &self.edges[piece.edge as usize];
            let [a, b] = piece.shares;
            let middle = piece.s.map(|s| s / 2.0).iter().sum::<f64>();
            let half = piece.t.map(|t| t / 2.0).iter().sum::<f64>();
            let at = |part: f64| {
                let (s, t) = self.place(edge, a + (b - a) * part / STEPS as f64);
                let s = s.unwrap_or(middle);
                [
                    s - turn_s * (s - middle).round(),
                    t - turn_t * (t - half).round(),
                ]
            };
            let mut last = piece.s[0];
            let mut sum = 0.0;
            for i in 0..STEPS {
                let is_end = i + 1 == STEPS;
                let next = if is_end {
                    piece.s[1]
                } else {
                    at(i as f64 + 1.0)[0]
                };
                sum += self.below(at(i as f64 + 0.5)[1]) * (next - last);
                last = next;
            }
            // The face is above a border that goes forward.
            size += if piece.is_forward { -sum } else { sum };
        }
        let [low, high] = self.range[1];
        // The top itself has no border. A border can be at the bottom.
        let bottom = if self.surface.t_turns() {
            low
        } else {
            low + 1e-9 * (high - low)
        };
        size + self.share_at(high) * self.below(high) - self.share_at(bottom) * self.below(low)
    }

    /// The share of the drawing that is inside, at the top or at the bottom.
    /// A plane and a cylinder have borders there.
    fn share_at(&self, t: f64) -> f64 {
        if matches!(self.surface.kind, Kind::Plane | Kind::Cylinder { .. }) {
            return 0.0;
        }
        if let Kind::Cone { .. } = self.surface.kind {
            // Without a border only at the tip, where the density is 0.
            let [here, high] = [t, self.range[1][1]].map(|t| self.surface.density(t));
            if here > 1e-6 * high {
                return 0.0;
            }
        }
        let mut ends: Vec<f64> = self.pieces.iter().flat_map(|p| p.s).collect();
        ends.extend(self.top_changes.iter().flatten());
        ends.extend([0.0, 1.0]);
        ends.sort_by(f64::total_cmp);
        ends.windows(2)
            .filter(|pair| pair[1] - pair[0] > 1e-9)
            .filter(|pair| self.contains([pair[0] / 2.0 + pair[1] / 2.0, t]))
            .map(|pair| pair[1] - pair[0])
            .sum()
    }
}
