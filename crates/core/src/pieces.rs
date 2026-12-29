//! Uniform points inside a thin closed mesh.
//!
//! The solid is cut into small solids that do not overlap, and that fill it
//! exactly. Each one is made of 3 tetrahedra. A tetrahedron is picked by its
//! volume, and then a uniform point in it. No point is refused, so the speed
//! does not depend on how thin the solid is.
//!
//! The pieces are made like this. Look at the mesh from the top, and cut this
//! flat view into rectangles, until each one shows few triangles. Where no
//! triangle is at a height, all of the rectangle is empty or full there. So the
//! triangles above and below this height go apart. Then cut each rectangle
//! along the edges of its triangles, into convex polygons. Now each
//! triangle is above or below all of a polygon, or not at all. Where two
//! triangles cross each other, cut there too. Then the triangles have the same
//! order from bottom to top over all of the polygon. So the solid over the
//! polygon is made of layers with a flat bottom and a flat top.
//!
//! Rounding moves the cuts a little, but it never makes a hole or an overlap:
//! the two sides of a cut share the same corners. And the faces over a polygon
//! come from an exact test at its center. So the count of faces is right
//! there, and an error is never larger than a cut that moved.

use crate::{
    even,
    flat::{pick, surrounds, tetrahedron_point, to_limits},
    solid::{box_around, place, seen_from_top, Frame, Part, Rule, Triangle},
    ShapeError, Uniform,
};

/// The corners of the polygons have an error of this size. A line this close
/// to all the corners on one of its sides does not cut a polygon.
const ROUNDING: f64 = 2e-15;

/// The direction of a side shorter than this is not known well.
const SHORT_SIDE: f64 = 1e-13;

/// The solid has no real volume when its mean thickness is below this, for a
/// size of about 1. At this limit, rounding changes the volume by about 0.1 %.
const THINNEST_WALL: f64 = 5e-14;

/// Rectangles with this many triangles are not cut again.
const FEW_TRIANGLES: usize = 8;
/// With more triangles than this, any cut that takes some away is good. Long
/// triangles are in both halves, so only the next cuts really help.
const MANY_TRIANGLES: usize = 32;

/// The most pieces, for each face of the mesh and in total. A piece takes 120
/// bytes. A mesh that needs more goes back to the boxes.
const PIECES_PER_FACE: usize = 50;
const LEAST_PIECES: usize = 400_000;
const MOST_PIECES: usize = 3_000_000;
/// The most triangles to look at, for each piece that is allowed.
const WORK_PER_PIECE: usize = 40;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Pieces {
    frame: Frame,
    pieces: Vec<Piece>,
    /// Each piece has 3 tetrahedra. This is the share of the volume taken by
    /// each tetrahedron and the ones before it.
    limits: Vec<f64>,
    volume: f64,
    low: [f64; 3],
    high: [f64; 3],
}

/// The solid between two triangles that have the same place in the flat view.
/// Each corner has its place in the flat view, its lowest and its highest
/// height.
///
/// Count the 3 low corners first, and then the 3 high ones. Corners 0 to 3, 1
/// to 4 and 2 to 5 are 3 tetrahedra that fill the piece. The volume of
/// tetrahedron i is a third of the flat area, times the thickness at corner i.
type Piece = [[f64; 4]; 3];

impl Pieces {
    /// The triangles must be closed, and turn counterclockwise in the frame.
    /// `bounds` are the lowest and highest corners of the mesh.
    ///
    /// Returns nothing when there are too many pieces.
    pub(crate) fn new(
        frame: &Frame,
        triangles: &[Triangle],
        signs: &[i32],
        rule: Rule,
        [low, high]: [[f64; 3]; 2],
        double_area: f64,
    ) -> Option<Result<Self, ShapeError>> {
        let mut cutter = Cutter::new(triangles, signs, rule);
        cutter.cut_space()?;
        let mut limits = cutter.sizes;
        // The sizes are 6 times the volumes.
        let volume = limits.iter().sum::<f64>() / 6.0;
        // The area counts both sides of a wall, and here it is doubled.
        if volume <= THINNEST_WALL * double_area / 4.0 {
            return Some(Err(ShapeError::NoVolume));
        }
        to_limits(&mut limits);
        limits.shrink_to_fit();
        cutter.pieces.shrink_to_fit();
        Some(Ok(Self {
            frame: frame.clone(),
            pieces: cutter.pieces,
            limits,
            volume,
            low,
            high,
        }))
    }

    /// The volume, without a random error.
    pub(crate) fn volume(&self) -> f64 {
        self.volume
    }

    #[inline]
    pub(crate) fn point(&self, random: &mut Uniform) -> [f64; 3] {
        let corners = self.tetrahedron(pick(&self.limits, random));
        self.place(tetrahedron_point(corners, random))
    }

    /// Returns a function that turns a point of the unit cube into a point of
    /// the solid. It is for even points.
    pub(crate) fn even_point(&self) -> impl Fn([f64; 3]) -> [f64; 3] + Sync + '_ {
        let center = |i| {
            self.tetrahedron(i).iter().fold([0.0; 3], |sum, p| {
                [0, 1, 2].map(|axis| sum[axis] + p[axis] / 4.0)
            })
        };
        let centers: Vec<_> = (0..self.limits.len()).map(center).collect();
        let (order, limits) = even::along_curve(&centers, &self.limits);
        move |[u, v, w]| {
            let (part, rest) = even::pick(&limits, u);
            let corners = self.tetrahedron(order[part]);
            self.place(even::tetrahedron_point(corners, [v, w, rest]))
        }
    }

    /// The corners of a tetrahedron, in the frame.
    fn tetrahedron(&self, number: usize) -> [[f64; 3]; 4] {
        let corners = &self.pieces[number / 3];
        let first = number % 3;
        [0, 1, 2, 3].map(|i| {
            let [x, y, low, high] = corners[(first + i) % 3];
            [x, y, if first + i < 3 { low } else { high }]
        })
    }

    fn place(&self, p: [f64; 3]) -> [f64; 3] {
        let p = self.frame.back(p);
        // Rounding must not move a point out of the box around the mesh.
        [0, 1, 2].map(|i| p[i].clamp(self.low[i], self.high[i]))
    }
}

/// A convex part of the flat view. Its corners turn counterclockwise.
type Polygon = Vec<[f64; 2]>;

/// A polygon that waits to be cut.
struct Waiting {
    polygon: Polygon,
    /// The triangles that can have an edge in it.
    to_cut: Vec<u32>,
    /// The pairs of triangles that cross each other, and that were used to cut
    /// it. Without this list, rounding could cut along the same line forever.
    crossings: Vec<[u32; 2]>,
}

/// A box with some triangles. No triangle goes through its bottom or its top.
struct Room {
    low: [f64; 3],
    high: [f64; 3],
    parts: Vec<Part>,
    /// The count of the faces below the box.
    count: i32,
}

struct Cutter<'a> {
    triangles: &'a [Triangle],
    boxes: Vec<[[f64; 3]; 2]>,
    signs: &'a [i32],
    rule: Rule,
    pieces: Vec<Piece>,
    /// 6 times the volume of each tetrahedron.
    sizes: Vec<f64>,
    most_pieces: usize,
    /// How many triangles can still be looked at.
    work_left: usize,
}

impl<'a> Cutter<'a> {
    fn new(triangles: &'a [Triangle], signs: &'a [i32], rule: Rule) -> Self {
        let wanted = LEAST_PIECES.max(PIECES_PER_FACE * triangles.len());
        let most_pieces = MOST_PIECES.min(wanted);
        Self {
            triangles,
            boxes: triangles.iter().map(|t| box_around(t)).collect(),
            signs,
            rule,
            pieces: Vec::new(),
            sizes: Vec::new(),
            most_pieces,
            work_left: WORK_PER_PIECE * most_pieces,
        }
    }

    fn work(&mut self, amount: usize) -> Option<()> {
        self.work_left = self.work_left.checked_sub(amount)?;
        (self.pieces.len() <= self.most_pieces).then_some(())
    }

    /// Cuts the space around the mesh into boxes, and then into pieces.
    fn cut_space(&mut self) -> Option<()> {
        let [low, high] = box_around(self.boxes.as_flattened());
        // Vertical triangles are here too. They are never above a point, but
        // the solid can start or stop at them.
        let all = 0..self.triangles.len() as u32;
        let mut waiting = vec![Room {
            low,
            high,
            parts: all.filter_map(|i| self.place(i, low, high)).collect(),
            count: 0,
        }];
        while let Some(room) = waiting.pop() {
            self.work(2 * room.parts.len())?;
            for floor in self.cut_by_height(room) {
                match self.cut_in_two(&floor) {
                    Some(halves) => waiting.extend(halves),
                    None => self.cut_along_edges(&floor)?,
                }
            }
        }
        Some(())
    }

    fn place(&self, triangle: u32, low: [f64; 3], high: [f64; 3]) -> Option<Part> {
        let i = triangle as usize;
        let [low, high] = [low, high].map(|[x, y, _]| [x, y]);
        place(triangle, &self.triangles[i], &self.boxes[i], low, high)
    }

    /// Cuts a box at the heights where it has no triangle.
    fn cut_by_height(&self, room: Room) -> Vec<Room> {
        let Room {
            low,
            high,
            mut parts,
            mut count,
        } = room;
        parts.sort_by(|p, q| p.low.total_cmp(&q.low));
        let center = [0, 1].map(|i| low[i] + (high[i] - low[i]) / 2.0);
        let mut floors = Vec::new();
        let mut bottom = low[2];
        while !parts.is_empty() {
            let mut reached = parts[0].high;
            let mut end = 1;
            while end < parts.len() && parts[end].low <= reached {
                reached = reached.max(parts[end].high);
                end += 1;
            }
            let rest = parts.split_off(end);
            let top = match rest.first() {
                Some(next) => reached + (next.low - reached) / 2.0,
                None => high[2],
            };
            let below = count;
            count += self.count_at(parts.iter().map(|part| part.triangle), center);
            floors.push(Room {
                low: [low[0], low[1], bottom],
                high: [high[0], high[1], top],
                parts,
                count: below,
            });
            bottom = top;
            parts = rest;
        }
        floors
    }

    /// Adds the signs of the triangles that are above or below a place.
    fn count_at(&self, triangles: impl Iterator<Item = u32>, place: [f64; 2]) -> i32 {
        triangles
            .map(|i| i as usize)
            .filter(|i| surrounds(seen_from_top(self.triangles[*i]), place))
            .map(|i| self.signs[i])
            .sum()
    }

    /// Cuts a box with a vertical cut. Returns nothing when that does not help.
    fn cut_in_two(&self, room: &Room) -> Option<[Room; 2]> {
        if room.parts.len() <= FEW_TRIANGLES {
            return None;
        }
        let half = |low, high| Room {
            low,
            high,
            parts: room
                .parts
                .iter()
                .filter_map(|part| self.place(part.triangle, low, high))
                .collect(),
            count: room.count,
        };
        let halves = [0, 1].map(|axis| {
            let (low, high) = (room.low[axis], room.high[axis]);
            // A corner in the middle of the others is the best place.
            let mut places: Vec<_> = room
                .parts
                .iter()
                .flat_map(|part| self.triangles[part.triangle as usize].map(|p| p[axis]))
                .filter(|v| low < *v && *v < high)
                .collect();
            let cut = if places.is_empty() {
                low + (high - low) / 2.0
            } else {
                let middle = places.len() / 2;
                *places.select_nth_unstable_by(middle, f64::total_cmp).1
            };
            if cut - low <= ROUNDING || high - cut <= ROUNDING {
                return None;
            }
            let (mut end, mut start) = (room.high, room.low);
            end[axis] = cut;
            start[axis] = cut;
            Some([half(room.low, end), half(start, room.high)])
        });
        // The number of pieces grows like the square of the triangles.
        let square = |room: &Room| (room.parts.len() * room.parts.len()) as f64;
        let cost = |[p, q]: &[Room; 2]| square(p) + square(q);
        halves
            .into_iter()
            .flatten()
            .min_by(|p, q| cost(p).total_cmp(&cost(q)))
            .filter(|best| {
                if room.parts.len() > MANY_TRIANGLES {
                    let most = best.iter().map(|half| half.parts.len()).max();
                    most.is_some_and(|most| 10 * most < 9 * room.parts.len())
                } else {
                    cost(best) < 0.9 * square(room)
                }
            })
    }

    /// Cuts a box along the edges of its triangles.
    fn cut_along_edges(&mut self, room: &Room) -> Option<()> {
        let ([x, y, _], [u, v, _]) = (room.low, room.high);
        let mut waiting = vec![Waiting {
            polygon: vec![[x, y], [u, y], [u, v], [x, v]],
            to_cut: room.parts.iter().map(|part| part.triangle).collect(),
            crossings: Vec::new(),
        }];
        while let Some(mut next) = waiting.pop() {
            self.work(next.to_cut.len() + 1)?;
            let mut halves = None;
            while let Some(&triangle) = next.to_cut.last() {
                halves = cut_by_triangle(&next.polygon, self.triangles[triangle as usize]);
                if halves.is_some() {
                    break;
                }
                next.to_cut.pop();
            }
            if halves.is_none() {
                self.work(room.parts.len())?;
                halves = self.fill(&next.polygon, room, &mut next.crossings);
            }
            if let Some(halves) = halves {
                waiting.extend(halves.map(|polygon| Waiting {
                    polygon,
                    to_cut: next.to_cut.clone(),
                    crossings: next.crossings.clone(),
                }));
            }
        }
        Some(())
    }

    /// Adds the pieces over a polygon that no edge cuts. When two triangles
    /// cross each other over it, it returns the two sides instead.
    fn fill(
        &mut self,
        polygon: &[[f64; 2]],
        room: &Room,
        crossings: &mut Vec<[u32; 2]>,
    ) -> Option<[Polygon; 2]> {
        let count = polygon.len() as f64;
        let center = [0, 1].map(|i| polygon.iter().map(|p| p[i]).sum::<f64>() / count);
        let triangles = room.parts.iter().map(|part| part.triangle);
        let mut stack: Vec<_> = triangles
            .filter(|i| surrounds(seen_from_top(self.triangles[*i as usize]), center))
            .map(|i| (height_at(self.triangles[i as usize], center), i))
            .collect();
        stack.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.cmp(&q.1)));

        for pair in stack.windows(2) {
            let pair = [pair[0].1, pair[1].1];
            let [lower, upper] = pair.map(|i| self.triangles[i as usize]);
            let gaps = polygon
                .iter()
                .map(|p| height_at(upper, *p) - height_at(lower, *p));
            let gaps: Vec<_> = gaps.collect();
            if !crossings.contains(&pair) && !crossings.contains(&[pair[1], pair[0]]) {
                if let Some(halves) = cut_by_sides(polygon, &gaps) {
                    crossings.push(pair);
                    return Some(halves);
                }
            }
        }

        // The bottom and the top of the box, when they are inside the solid.
        let level = |z: f64| [[0.0, 0.0, z], [1.0, 0.0, z], [0.0, 1.0, z]];
        let mut faces_below = room.count;
        let is_inside = self.rule.is_inside(faces_below);
        let mut bottom = is_inside.then(|| level(room.low[2]));
        for (_, i) in stack {
            faces_below += self.signs[i as usize];
            match (bottom, self.rule.is_inside(faces_below)) {
                (None, true) => bottom = Some(self.triangles[i as usize]),
                (Some(from), false) => {
                    self.add_pieces(polygon, from, self.triangles[i as usize]);
                    bottom = None;
                }
                _ => {}
            }
        }
        if let Some(from) = bottom {
            self.add_pieces(polygon, from, level(room.high[2]));
        }
        None
    }

    /// Adds the solid over a polygon, between two triangles.
    fn add_pieces(&mut self, polygon: &[[f64; 2]], bottom: Triangle, top: Triangle) {
        let heights = |p: &[f64; 2]| {
            let low = height_at(bottom, *p);
            [p[0], p[1], low, low.max(height_at(top, *p))]
        };
        let corners: Vec<[f64; 4]> = polygon.iter().map(heights).collect();
        for i in 2..corners.len() {
            let piece = [corners[0], corners[i - 1], corners[i]];
            let area = cross(piece.map(|[x, y, _, _]| [x, y]));
            let sizes = piece.map(|[_, _, low, high]| area * (high - low));
            if area > 0.0 && sizes.iter().any(|size| *size > 0.0) {
                self.pieces.push(piece);
                self.sizes.extend(sizes);
            }
        }
    }
}

/// Twice the area of a triangle, with rounding.
fn cross([a, b, c]: [[f64; 2]; 3]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// Returns the height of the plane of a triangle at a place in the flat view.
///
/// The place is in the triangle, but rounding can move it a little outside. On
/// a steep triangle the height could then be far too large, so it stays between
/// the heights of the corners.
fn height_at([a, b, c]: Triangle, p: [f64; 2]) -> f64 {
    let flat = |q: [f64; 3]| [q[0], q[1]];
    let area = cross([flat(a), flat(b), flat(c)]);
    let to_b = cross([flat(a), p, flat(c)]) / area;
    let to_c = cross([flat(a), flat(b), p]) / area;
    let height = a[2] + (to_b * (b[2] - a[2]) + to_c * (c[2] - a[2]));
    let low = a[2].min(b[2]).min(c[2]);
    let high = a[2].max(b[2]).max(c[2]);
    // Without an area, the height is not a number. `max` then gives `low`.
    height.max(low).min(high)
}

/// Cuts a convex polygon along an edge of a triangle that goes through it.
fn cut_by_triangle(polygon: &[[f64; 2]], triangle: Triangle) -> Option<[Polygon; 2]> {
    let [a, b, c] = triangle.map(|[x, y, _]| [x, y]);
    [[a, b], [b, c], [c, a]].into_iter().find_map(|[from, to]| {
        let along = [to[0] - from[0], to[1] - from[1]];
        let length = (along[0] * along[0] + along[1] * along[1]).sqrt();
        if length <= ROUNDING {
            return None;
        }
        let sides: Vec<_> = polygon
            .iter()
            .map(|p| (along[0] * (p[1] - from[1]) - along[1] * (p[0] - from[0])) / length)
            .collect();
        if !is_cut(&sides) || !goes_through(polygon, from, to) {
            return None;
        }
        cut_by_sides(polygon, &sides)
    })
}

/// Tells if a line really has a part of a polygon on each side.
fn is_cut(sides: &[f64]) -> bool {
    sides.iter().any(|d| *d > ROUNDING) && sides.iter().any(|d| *d < -ROUNDING)
}

/// Tells if a part of the edge is inside a convex polygon.
///
/// When rounding makes this unclear, the answer is yes. A cut that was not
/// needed changes nothing, but a missing cut gives a wrong solid.
fn goes_through(polygon: &[[f64; 2]], from: [f64; 2], to: [f64; 2]) -> bool {
    let (mut start, mut end) = (0.0f64, 1.0f64);
    for i in 0..polygon.len() {
        let (p, q) = (polygon[i], polygon[(i + 1) % polygon.len()]);
        // Rounding can turn a very short side to any direction.
        if (0..2).all(|k| (q[k] - p[k]).abs() < SHORT_SIDE) {
            continue;
        }
        let (at_start, at_end) = (cross([p, q, from]), cross([p, q, to]));
        if at_start <= 0.0 && at_end <= 0.0 {
            return false;
        }
        let place = at_start / (at_start - at_end);
        if at_start < 0.0 {
            start = start.max(place);
        } else if at_end < 0.0 {
            end = end.min(place);
        }
    }
    start < end
}

/// Cuts a convex polygon in two. Each corner has a number, which changes
/// evenly over the polygon. The cut is where the number is 0.
///
/// A corner that is almost on the cut is used as it is. A new corner at almost
/// the same place would make a side with a random direction.
fn cut_by_sides(polygon: &[[f64; 2]], sides: &[f64]) -> Option<[Polygon; 2]> {
    if !is_cut(sides) {
        return None;
    }
    let mut halves = [Vec::new(), Vec::new()];
    for i in 0..polygon.len() {
        let next = (i + 1) % polygon.len();
        let (p, q) = (polygon[i], polygon[next]);
        let (at_p, at_q) = (sides[i], sides[next]);
        if at_p >= -ROUNDING {
            halves[0].push(p);
        }
        if at_p <= ROUNDING {
            halves[1].push(p);
        }
        if at_p.min(at_q) < -ROUNDING && at_p.max(at_q) > ROUNDING {
            let share = at_p / (at_p - at_q);
            let cut = [0, 1].map(|k| p[k] + share * (q[k] - p[k]));
            halves[0].push(cut);
            halves[1].push(cut);
        }
    }
    Some(halves)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        flat::turn,
        hull::{convex_hull, height},
        solid::{is_above, Filled},
        Shape, Sphere,
    };

    fn turned([x, y, z]: [f64; 3], angle: f64) -> [f64; 3] {
        let (sin, cos) = angle.sin_cos();
        let (x, y) = (cos * x - sin * y, sin * x + cos * y);
        let (y, z) = (cos * y - sin * z, sin * y + cos * z);
        [x, y, z]
    }

    fn hull(points: &[[f64; 3]]) -> Vec<Triangle> {
        let triangles = convex_hull(points).unwrap_or_default();
        triangles.iter().map(|t| t.map(|i| points[i])).collect()
    }

    fn six_volumes(triangles: &[Triangle]) -> f64 {
        let volume = |t: &Triangle| -height(*t, triangles[0][0]);
        triangles.iter().map(volume).sum()
    }

    /// Cuts a solid of any thickness, seen from the top.
    fn cut(triangles: &[Triangle], rule: Rule) -> Pieces {
        let mut signs = Vec::new();
        let from_top = |[a, b, c]: &Triangle| {
            let area = turn([a, b, c].map(|[x, y, _]| [*x, *y]));
            signs.push(if area < 0.0 { -1 } else { 1 });
            if area < 0.0 {
                [*a, *c, *b]
            } else {
                [*a, *b, *c]
            }
        };
        let triangles: Vec<_> = triangles.iter().map(from_top).collect();
        let bounds = box_around(triangles.as_flattened());
        let frame = Frame::from_top();
        Pieces::new(&frame, &triangles, &signs, rule, bounds, 1.0)
            .expect("there are few pieces")
            .expect("there is a volume")
    }

    /// Finds how many pieces hold a point.
    fn holders(pieces: &Pieces, p: [f64; 3]) -> usize {
        let is_in = |piece: &&Piece| {
            let flat = piece.map(|[x, y, _, _]| [x, y]);
            let sides = [[0, 1], [1, 2], [2, 0]].map(|side| side.map(|i: usize| flat[i]));
            let bottom = piece.map(|[x, y, low, _]| [x, y, low]);
            let top = piece.map(|[x, y, _, high]| [x, y, high]);
            let place = [p[0], p[1]];
            surrounds(sides, place)
                && height_at(bottom, place) < p[2]
                && p[2] < height_at(top, place)
        };
        pieces.pieces.iter().filter(is_in).count()
    }

    fn random_point(random: &mut Uniform) -> [f64; 3] {
        [0, 1, 2].map(|_| random.range(-1.0, 1.0))
    }

    /// Solids that overlap, touch, or are inside each other. In half of the
    /// rounds, the corners are on a small grid.
    fn random_solids(round: usize, random: &mut Uniform) -> Vec<Triangle> {
        (0..1 + round % 4)
            .flat_map(|_| {
                let points: Vec<_> = (0..12)
                    .map(|_| {
                        random_point(random).map(|v| {
                            if round.is_multiple_of(2) {
                                (3.0 * v).round() / 3.0
                            } else {
                                v
                            }
                        })
                    })
                    .collect();
                hull(&points)
            })
            .collect()
    }

    /// The pieces must hold the same points as a test with all the triangles,
    /// and each point only once. They must have the same volume as the boxes.
    #[test]
    fn pieces_are_the_same_solid_as_the_boxes() {
        let mut random = Uniform::new(1, 0);
        for round in 0..48 {
            let triangles = random_solids(round, &mut random);
            for rule in [Rule::Odd, Rule::NotZero] {
                let pieces = cut(&triangles, rule);
                for _ in 0..200 {
                    let p = random_point(&mut random);
                    let count = triangles.iter().map(|&[a, b, c]| {
                        let area = turn([a, b, c].map(|[x, y, _]| [x, y]));
                        if area > 0.0 {
                            i32::from(is_above(p, [a, b, c]))
                        } else if area < 0.0 {
                            -i32::from(is_above(p, [a, c, b]))
                        } else {
                            0
                        }
                    });
                    let expected = usize::from(rule.is_inside(count.sum()));
                    assert_eq!(holders(&pieces, p), expected, "round {round}: {p:?}");
                }
                let Ok(Filled::Boxes(solid)) = Filled::new(&triangles, rule) else {
                    panic!("round {round} is not thin");
                };
                let volume = pieces.volume();
                let [low, high] = solid.volume_bounds();
                assert!(low <= volume * (1.0 + 1e-12) && volume <= high * (1.0 + 1e-12));
                let measured = high * solid.measure_inside();
                assert!(
                    (measured / volume - 1.0).abs() < 0.05,
                    "{measured} {volume}"
                );
            }
        }
    }

    /// Without overlaps, the volume is known.
    #[test]
    fn volumes_are_exact() {
        let mut random = Uniform::new(2, 0);
        for _ in 0..200 {
            let points: Vec<_> = (0..12).map(|_| random_point(&mut random)).collect();
            let triangles = hull(&points);
            let expected = six_volumes(&triangles) / 6.0;
            let volume = cut(&triangles, Rule::Odd).volume();
            assert!(
                (volume / expected - 1.0).abs() < 1e-12,
                "{volume} {expected}"
            );
        }
    }

    /// Walls between a solid and a smaller copy of it, down to the thinnest
    /// one. In the last one, the corners themselves have an error of 0.01 %.
    #[test]
    fn thin_walls_have_the_right_volume() {
        let cube = |i: usize| [0, 1, 2].map(|k| if i >> k & 1 == 0 { -1.0 } else { 1.0 });
        let ball = Sphere::new(1.0, [0.0; 3]).unwrap().sample_surface(300, 1);
        for (points, angle) in [
            ((0..8).map(cube).collect::<Vec<_>>(), 0.4),
            ((0..8).map(cube).collect(), 1.2),
            (ball.clone(), 0.0),
            (ball, 0.7),
        ] {
            for (wall, error) in [(1e-3, 1e-11), (1e-6, 1e-8), (1e-9, 1e-5), (1e-12, 1e-3)] {
                let copy = |size: f64| -> Vec<Triangle> {
                    let points = points.iter().map(|p| turned(p.map(|v| v * size), angle));
                    hull(&points.collect::<Vec<_>>())
                };
                let mut triangles = copy(1.0);
                let full = six_volumes(&triangles) / 6.0;
                triangles.extend(copy(1.0 - wall));
                let pieces = cut(&triangles, Rule::Odd);
                let expected = full * wall * (3.0 - 3.0 * wall + wall * wall);
                let volume = pieces.volume();
                assert!(
                    (volume / expected - 1.0).abs() < error,
                    "{wall}: {volume} {expected}"
                );
            }
            // Too thin.
            let mut triangles = hull(&points);
            triangles.extend(hull(
                &points
                    .iter()
                    .map(|p| p.map(|v| v * (1.0 - 1e-14)))
                    .collect::<Vec<_>>(),
            ));
            assert_eq!(
                Filled::new(&triangles, Rule::Odd),
                Err(ShapeError::NoVolume)
            );
        }
    }

    /// Small tetrahedra with corners on a small grid cross each other in all
    /// ways: on a side, on a corner, or at the same place.
    #[test]
    fn pieces_do_not_overlap_when_faces_touch() {
        let mut random = Uniform::new(3, 0);
        for _ in 0..300 {
            let mut triangles = Vec::new();
            while triangles.len() < 12 {
                let points =
                    [0; 4].map(|_| random_point(&mut random).map(|v| (2.0 * v).round() / 2.0));
                triangles.extend(hull(&points));
            }
            let pieces = cut(&triangles, Rule::NotZero);
            let volume = |piece: &Piece| {
                let area = turn(piece.map(|[x, y, _, _]| [x, y])) / 2.0;
                area * piece
                    .iter()
                    .map(|[_, _, low, high]| high - low)
                    .sum::<f64>()
                    / 3.0
            };
            let sum: f64 = pieces.pieces.iter().map(volume).sum();
            assert!((sum / pieces.volume() - 1.0).abs() < 1e-12);
            for _ in 0..50 {
                let p = random_point(&mut random);
                let one = |t: &[Triangle]| t.iter().all(|t| height(*t, p) < 0.0);
                let expected = usize::from(triangles.chunks(4).any(one));
                assert_eq!(holders(&pieces, p), expected, "{p:?} in {triangles:?}");
            }
        }
    }
}
