use std::{cmp::Ordering, collections::VecDeque};

use crate::{
    batch,
    even::{self, Part},
    flat::{
        extent, in_triangle, mix, on_edge, part_at, scale, surrounds, to_limits, turn, THINNEST,
    },
    math::length,
    region::{box_around, edge_length, edge_normal, is_in_outline},
    shape::check_vertices,
    Region, Shape, ShapeError, Uniform,
};

/// A polygon in 2D, given by its vertices in order. Its boundary is the
/// outline, and the outlines of its holes.
///
/// It can be convex or not, and turn in either direction.
#[derive(Debug, Clone, PartialEq)]
pub struct Polygon {
    vertices: Vec<[f64; 2]>,
    holes: Vec<Vec<[f64; 2]>>,
    /// The edges of the outline, then the edges of each hole.
    edges: Vec<[[f64; 2]; 2]>,
    /// Share of the boundary taken by each edge and the edges before it.
    edge_limits: Vec<f64>,
    /// Triangles that cover the polygon without overlap.
    triangles: Vec<[[f64; 2]; 3]>,
    /// Share of the area taken by each triangle and the ones before it.
    triangle_limits: Vec<f64>,
}

impl Polygon {
    /// Creates a polygon from at least 3 finite vertices.
    ///
    /// The last vertex is joined to the first one, so do not repeat it. The
    /// outline must not cross or touch itself. Vertices in the middle of a
    /// straight side are fine.
    ///
    /// The polygon is cut into triangles here. The time can grow like the
    /// square of the number of vertices. The time per point barely grows.
    pub fn new(vertices: &[[f64; 2]]) -> Result<Self, ShapeError> {
        Self::with_holes(vertices, &[] as &[[[f64; 2]; 0]])
    }

    /// Creates a polygon with holes. Each hole is a list of at least 3
    /// vertices, like the outline.
    ///
    /// The holes must be inside the outline. They must not touch or overlap
    /// each other, and they must not touch the outline.
    pub fn with_holes(
        vertices: &[[f64; 2]],
        holes: &[impl AsRef<[[f64; 2]]>],
    ) -> Result<Self, ShapeError> {
        let holes: Vec<_> = holes.iter().map(|hole| hole.as_ref().to_vec()).collect();
        let rings = || std::iter::once(vertices).chain(holes.iter().map(Vec::as_slice));
        if rings().any(|ring| ring.len() < 3) {
            return Err(ShapeError::TooFewVertices);
        }
        let all: Vec<_> = rings().flatten().copied().collect();
        check_vertices(&all)?;
        let mut scaled = all.clone();
        scale(&mut scaled);
        let mut rest = scaled.as_slice();
        let scaled_rings: Vec<_> = rings()
            .map(|ring| {
                let (first, others) = rest.split_at(ring.len());
                rest = others;
                first
            })
            .collect();
        check_rings(&scaled_rings)?;
        // Each valid polygon can be cut, so this error should never happen.
        let ring = join_rings(&scaled, &scaled_rings).ok_or(ShapeError::TouchingHoles)?;
        let corners: Vec<_> = ring.iter().map(|i| scaled[*i]).collect();
        let triangles = triangulate(&corners).ok_or(ShapeError::SelfIntersectingPolygon)?;
        let triangles: Vec<_> = triangles.iter().map(|t| t.map(|i| ring[i])).collect();

        let mut edge_limits: Vec<_> = scaled_rings
            .iter()
            .flat_map(|ring| edges(ring))
            .map(|[from, to]| length([to[0] - from[0], to[1] - from[1]]))
            .collect();
        to_limits(&mut edge_limits);
        let mut triangle_limits: Vec<_> = triangles
            .iter()
            .map(|t| turn(t.map(|i| scaled[i])))
            .collect();
        to_limits(&mut triangle_limits);
        Ok(Self {
            vertices: vertices.to_vec(),
            edges: rings().flat_map(edges).collect(),
            edge_limits,
            triangles: triangles.iter().map(|t| t.map(|i| all[i])).collect(),
            triangle_limits,
            holes,
        })
    }

    /// The vertices of the outline, in the order that was given.
    pub fn vertices(&self) -> &[[f64; 2]] {
        &self.vertices
    }

    /// The vertices of each hole, in the order that was given.
    pub fn holes(&self) -> &[Vec<[f64; 2]>] {
        &self.holes
    }

    /// For the GPU crate, which must pick the same edge as this crate. The
    /// edges of the holes come after the edges of the outline.
    #[doc(hidden)]
    pub fn edge_limits(&self) -> &[f64] {
        &self.edge_limits
    }

    /// Triangles that cover the polygon without overlap.
    pub fn triangles(&self) -> &[[[f64; 2]; 3]] {
        &self.triangles
    }

    /// For the GPU crate, which must pick the same triangle as this crate.
    #[doc(hidden)]
    pub fn triangle_limits(&self) -> &[f64] {
        &self.triangle_limits
    }

    /// Large triangles must get more points than small triangles.
    #[inline(always)]
    fn inside(&self, [pick, s, t]: [f64; 3]) -> [f64; 2] {
        let triangle = self.triangles[part_at(&self.triangle_limits, pick)];
        in_triangle(triangle, [s, t])
    }

    /// Long edges must get more points than short edges.
    #[inline(always)]
    fn on_surface(&self, [pick, share]: [f64; 2]) -> [f64; 2] {
        on_edge(self.edges[part_at(&self.edge_limits, pick)], share)
    }
}

impl Shape<2> for Polygon {
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 2] {
        self.inside(random.units())
    }

    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 2] {
        self.on_surface(random.units())
    }

    fn interior_points(&self, random: &mut Uniform, out: &mut [[f64; 2]]) {
        batch::fill(self, random, out, Self::inside);
    }

    fn surface_points(&self, random: &mut Uniform, out: &mut [[f64; 2]]) {
        batch::fill(self, random, out, Self::on_surface);
    }

    fn fill_interior_even(&self, out: &mut [[f64; 2]], seed: u64) {
        even::fill(out, seed, Part::Interior, |[u, v, _]| {
            let (triangle, rest) = even::pick(&self.triangle_limits, u);
            even::triangle_point(self.triangles[triangle], [rest, v])
        });
    }

    fn fill_surface_even(&self, out: &mut [[f64; 2]], seed: u64) {
        even::fill(out, seed, Part::Surface, |[u, _, _]| {
            let (edge, t) = even::pick(&self.edge_limits, u);
            let [from, to] = self.edges[edge];
            mix(from, [to], [t])
        });
    }
}

impl Region<2> for Polygon {
    /// The time grows with the number of edges.
    fn contains(&self, p: [f64; 2]) -> bool {
        is_in_outline(self.edges.iter().copied(), p)
    }

    fn bounds(&self) -> [[f64; 2]; 2] {
        box_around(&self.vertices)
    }

    fn interior_size(&self) -> Option<f64> {
        let mut scaled = self.triangles.clone();
        let power = scale(scaled.as_flattened_mut());
        let double_area: f64 = scaled.iter().map(|t| turn(*t)).sum();
        Some(double_area / 2.0 * power * power)
    }

    fn surface_size(&self) -> Option<f64> {
        Some(self.edges.iter().map(|edge| edge_length(*edge)).sum())
    }

    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; 2], [f64; 2])> {
        let [pick, share] = random.units();
        let edge = self.edges[part_at(&self.edge_limits, pick)];
        Some((on_edge(edge, share), edge_normal(edge)))
    }
}

/// Checks the outline (the first ring) and the holes (all the others).
fn check_rings(rings: &[&[[f64; 2]]]) -> Result<(), ShapeError> {
    if rings.iter().any(|ring| is_flat(ring)) {
        return Err(ShapeError::FlatPolygon);
    }
    match find_touch(rings) {
        Some([i, j]) if i == j => return Err(ShapeError::SelfIntersectingPolygon),
        Some(_) => return Err(ShapeError::TouchingHoles),
        None => {}
    }
    // The rings do not touch. So a ring is inside another one when one of its
    // vertices is.
    let is_in = |i: usize, j: usize| surrounds(edges(rings[j]), rings[i][0]);
    for hole in 1..rings.len() {
        if !is_in(hole, 0) {
            return Err(ShapeError::HoleOutside);
        }
        if (1..rings.len()).any(|other| other != hole && is_in(hole, other)) {
            return Err(ShapeError::TouchingHoles);
        }
    }
    Ok(())
}

fn edges(vertices: &[[f64; 2]]) -> impl Iterator<Item = [[f64; 2]; 2]> + '_ {
    let next = vertices.iter().cycle().skip(1);
    vertices.iter().zip(next).map(|(from, to)| [*from, *to])
}

/// Tells if all the vertices are on one line, or too close to it.
fn is_flat(vertices: &[[f64; 2]]) -> bool {
    let start = vertices[0];
    let distance = |p: &[f64; 2]| length([p[0] - start[0], p[1] - start[1]]);
    let farthest = vertices
        .iter()
        .copied()
        .max_by(|p, q| distance(p).total_cmp(&distance(q)))
        .unwrap_or(start);
    let size = extent(vertices);
    vertices
        .iter()
        .all(|p| turn([start, farthest, *p]).abs() <= THINNEST * size * size)
}

/// Tells if `p` is in the smallest box around two points.
fn in_box(p: [f64; 2], [a, b]: [[f64; 2]; 2]) -> bool {
    (0..2).all(|i| a[i].min(b[i]) <= p[i] && p[i] <= a[i].max(b[i]))
}

/// Tells if two edges share a point. Their ends are included.
fn edges_touch([a, b]: [[f64; 2]; 2], [c, d]: [[f64; 2]; 2]) -> bool {
    let (c_side, d_side) = (turn([a, b, c]), turn([a, b, d]));
    let (a_side, b_side) = (turn([c, d, a]), turn([c, d, b]));
    let across = |p: f64, q: f64| (p > 0.0 && q < 0.0) || (p < 0.0 && q > 0.0);
    (across(c_side, d_side) && across(a_side, b_side))
        || (c_side == 0.0 && in_box(c, [a, b]))
        || (d_side == 0.0 && in_box(d, [a, b]))
        || (a_side == 0.0 && in_box(a, [c, d]))
        || (b_side == 0.0 && in_box(b, [c, d]))
}

/// Tells if an edge goes back over the edge just before it.
fn folds_back([a, b]: [[f64; 2]; 2], [_, c]: [[f64; 2]; 2]) -> bool {
    turn([a, b, c]) == 0.0 && (in_box(c, [a, b]) || in_box(a, [b, c]))
}

/// Tells if the outline crosses or touches itself, or repeats a vertex.
pub(crate) fn touches_itself(vertices: &[[f64; 2]]) -> bool {
    find_touch(&[vertices]).is_some()
}

/// Looks for two edges that touch, and returns the numbers of their rings. An
/// edge always touches the next edge of its ring, so this does not count.
fn find_touch(rings: &[&[[f64; 2]]]) -> Option<[usize; 2]> {
    let edges: Vec<_> = rings.iter().flat_map(|ring| edges(ring)).collect();
    // The ring of each edge, and the edge that comes after it.
    let mut ring_of = Vec::with_capacity(edges.len());
    let mut next = Vec::with_capacity(edges.len());
    for (number, ring) in rings.iter().enumerate() {
        let first = next.len();
        ring_of.extend(ring.iter().map(|_| number));
        next.extend((1..ring.len()).map(|i| first + i).chain([first]));
    }
    if let Some(i) = edges.iter().position(|[from, to]| from == to) {
        return Some([ring_of[i]; 2]);
    }
    let low = |i: usize, axis: usize| edges[i][0][axis].min(edges[i][1][axis]);
    let high = |i: usize, axis: usize| edges[i][0][axis].max(edges[i][1][axis]);
    // Edges sorted from left to right. An edge can only touch the ones that
    // start before its right end. So most pairs are never looked at.
    let mut order: Vec<_> = (0..edges.len()).collect();
    // `min` gives -0 or 0 for two equal numbers, and systems differ in this. So
    // -0 and 0 must count as equal here.
    let compare = |i: usize, j: usize| low(i, 0).partial_cmp(&low(j, 0));
    order.sort_by(|i, j| compare(*i, *j).unwrap_or(Ordering::Equal));
    let follows = |i: usize, j: usize| j == next[i];
    order.iter().enumerate().find_map(|(place, &i)| {
        order[place + 1..]
            .iter()
            .take_while(|&&j| low(j, 0) <= high(i, 0))
            .filter(|&&j| low(j, 1) <= high(i, 1) && low(i, 1) <= high(j, 1))
            .find(|&&j| {
                if follows(i, j) {
                    folds_back(edges[i], edges[j])
                } else if follows(j, i) {
                    folds_back(edges[j], edges[i])
                } else {
                    edges_touch(edges[i], edges[j])
                }
            })
            .map(|&j| [ring_of[i], ring_of[j]])
    })
}

/// Tells if a closed outline turns clockwise.
fn is_clockwise(vertices: &[[f64; 2]]) -> bool {
    // The leftmost vertex always points out of the polygon.
    // `total_cmp` would be wrong here: it puts -0 before 0.
    let n = vertices.len();
    let leftmost = (0..n).min_by(|&i, &j| compare(&vertices[i], &vertices[j]));
    leftmost.is_some_and(|i| turn([(i + n - 1) % n, i, (i + 1) % n].map(|i| vertices[i])) < 0.0)
}

/// Orders vertices from left to right, then from bottom to top.
fn compare(p: &[f64; 2], q: &[f64; 2]) -> Ordering {
    p.partial_cmp(q).unwrap_or(Ordering::Equal)
}

/// Joins the holes to the outline, to get one ring. Returns the numbers of
/// its vertices.
///
/// Each hole is joined by a bridge: an edge that the ring follows to the hole,
/// and follows back after a full turn around it. So the ends of a bridge are
/// twice in the ring. Without holes, the ring is the outline as it is.
fn join_rings(vertices: &[[f64; 2]], rings: &[&[[f64; 2]]]) -> Option<Vec<usize>> {
    let mut first = 0;
    let mut numbers = rings.iter().map(|ring| {
        first += ring.len();
        (first - ring.len()..first).collect::<Vec<_>>()
    });
    let mut ring = numbers.next()?;
    if rings.len() == 1 {
        return Some(ring);
    }
    if is_clockwise(rings[0]) {
        ring.reverse();
    }
    // Each hole turns the other way, and starts at its leftmost vertex.
    let mut holes: Vec<_> = numbers
        .zip(&rings[1..])
        .map(|(mut hole, points)| {
            if !is_clockwise(points) {
                hole.reverse();
            }
            let leftmost =
                (0..hole.len()).min_by(|&i, &j| compare(&vertices[hole[i]], &vertices[hole[j]]));
            hole.rotate_left(leftmost.unwrap_or(0));
            hole
        })
        .collect();
    // From left to right, all that is on the left of a hole is in the ring
    // already. So the leftmost vertex of the hole can see a vertex of the ring
    // on its left.
    holes.sort_by(|p, q| compare(&vertices[p[0]], &vertices[q[0]]));
    for hole in holes {
        let start = hole[0];
        let place = find_bridge(vertices[start], &ring, vertices)?;
        let bridge = [start, ring[place]];
        ring.splice(place + 1..place + 1, hole.into_iter().chain(bridge));
    }
    Some(ring)
}

/// Finds the place in the ring of a vertex on the left of `from`, with nothing
/// between the two.
fn find_bridge(from: [f64; 2], ring: &[usize], vertices: &[[f64; 2]]) -> Option<usize> {
    let n = ring.len();
    let at = |place: usize| vertices[ring[place % n]];
    let distance = |place: usize| {
        let to = at(place);
        let (x, y) = (to[0] - from[0], to[1] - from[1]);
        x * x + y * y
    };
    let mut places: Vec<_> = (0..n)
        .filter(|&place| compare(&at(place), &from).is_lt())
        .collect();
    // The closest vertex is often free, so few of them are tested.
    places.sort_by(|&i, &j| distance(i).total_cmp(&distance(j)));
    places.into_iter().find(|&place| {
        let to = at(place);
        // A vertex can be twice in the ring. Only one of the two has the
        // bridge on its inner side.
        let (before, after) = (at(place + n - 1), at(place + 1));
        let starts_inside = if turn([before, to, after]) > 0.0 {
            turn([to, from, before]) > 0.0 && turn([from, to, after]) > 0.0
        } else {
            turn([to, from, after]) < 0.0 || turn([from, to, before]) < 0.0
        };
        starts_inside
            && (0..n).all(|i| {
                let [a, b] = [at(i), at(i + 1)];
                let blocks = |other| turn([from, to, other]) == 0.0 && in_box(other, [from, to]);
                if a == to {
                    !blocks(b)
                } else if b == to {
                    !blocks(a)
                } else {
                    !edges_touch([from, to], [a, b])
                }
            })
    })
}

/// Cuts a simple polygon into triangles. Returns the vertices of each one.
///
/// An ear is a triangle made of 3 vertices in a row, with no other vertex in
/// it. Each simple polygon has an ear. So cut one off, and start again.
///
/// The polygon can also be a ring made by [`join_rings`].
pub(crate) fn triangulate(vertices: &[[f64; 2]]) -> Option<Vec<[usize; 3]>> {
    let n = vertices.len();
    let mut next: Vec<_> = (0..n).map(|i| (i + 1) % n).collect();
    let mut previous: Vec<_> = (0..n).map(|i| (i + n - 1) % n).collect();
    // Read a clockwise outline backwards.
    if is_clockwise(vertices) {
        std::mem::swap(&mut next, &mut previous);
    }

    // If a triangle holds a vertex, it also holds one that does not point
    // out. So the others need no check. Cutting an ear never adds such a
    // vertex.
    let points_out = |ear: [usize; 3]| turn(ear.map(|i| vertices[i])) > 0.0;
    let mut inward: Vec<_> = (0..n)
        .filter(|&i| !points_out([previous[i], i, next[i]]))
        .collect();

    // Cutting an ear can only turn its two neighbors into new ears. So a vertex
    // that failed is tested again only when its neighbors change.
    let mut to_test: VecDeque<_> = (0..n).collect();
    let mut is_cut = vec![false; n];
    let mut triangles = Vec::with_capacity(n - 2);
    while triangles.len() < n - 2 {
        let current = to_test.pop_front()?;
        let ear = [previous[current], current, next[current]];
        if is_cut[current] || !points_out(ear) || holds_a_vertex(ear, &inward, vertices) {
            continue;
        }
        let [before, _, after] = ear;
        triangles.push(ear);
        is_cut[current] = true;
        next[before] = after;
        previous[after] = before;
        inward.retain(|&i| (i != before && i != after) || !points_out([previous[i], i, next[i]]));
        to_test.extend([before, after]);
    }
    Some(triangles)
}

/// Tells if one of the other vertices is in the triangle or on its sides.
/// Vertices at the same place as a corner do not count.
fn holds_a_vertex(triangle: [usize; 3], others: &[usize], vertices: &[[f64; 2]]) -> bool {
    let [a, b, c] = triangle.map(|i| vertices[i]);
    let low = [0, 1].map(|i| a[i].min(b[i]).min(c[i]));
    let high = [0, 1].map(|i| a[i].max(b[i]).max(c[i]));
    others.iter().any(|&i| {
        let p = vertices[i];
        // The box is a fast first check.
        in_box(p, [low, high])
            && ![a, b, c].contains(&p)
            && turn([a, b, p]) >= 0.0
            && turn([b, c, p]) >= 0.0
            && turn([c, a, p]) >= 0.0
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Small grids give many vertices on one line, and many vertices that
    /// almost touch. All the areas are whole numbers here, so they are exact.
    #[test]
    fn triangles_cover_small_random_polygons() {
        let mut random = Uniform::new(1, 0);
        let mut simple = 0;
        for round in 0..200_000 {
            let vertices: Vec<_> = (0..4 + round % 6)
                .map(|_| [0, 1].map(|_| random.range(0.0, 5.0).floor()))
                .collect();
            if is_flat(&vertices) || touches_itself(&vertices) {
                continue;
            }
            simple += 1;
            let area: f64 = edges(&vertices)
                .map(|[p, q]| p[0] * q[1] - p[1] * q[0])
                .sum();
            let triangles = triangulate(&vertices).expect("the polygon can be cut");
            let areas: Vec<_> = triangles
                .iter()
                .map(|t| turn(t.map(|i| vertices[i])))
                .collect();
            assert_eq!(triangles.len(), vertices.len() - 2, "{vertices:?}");
            assert!(areas.iter().all(|a| *a > 0.0), "{vertices:?}");
            assert_eq!(areas.iter().sum::<f64>().abs(), area.abs(), "{vertices:?}");
        }
        assert!(simple > 10_000, "only {simple} simple polygons");
    }

    /// The same small grids, now with up to 3 holes.
    #[test]
    fn triangles_cover_small_random_polygons_with_holes() {
        let mut random = Uniform::new(2, 0);
        let mut ring = |corners: usize, low: [f64; 2], side: f64| -> Vec<[f64; 2]> {
            let mut value = |low: f64| random.range(low, low + side).floor();
            (0..corners)
                .map(|_| [value(low[0]), value(low[1])])
                .collect()
        };
        let mut points = Uniform::new(3, 0);
        let mut valid = [0; 4];
        for round in 0..300_000 {
            // Turning around the middle makes most outlines simple.
            let mut outline = ring(5 + round % 8, [0.0; 2], 15.0);
            let angle = |p: &[f64; 2]| (p[1] - 7.2).atan2(p[0] - 7.4);
            outline.sort_by(|p, q| angle(p).total_cmp(&angle(q)));
            let mut rings = vec![outline];
            for hole in 0..1 + round % 3 {
                let low = ring(1, [2.0; 2], 9.0)[0];
                rings.push(ring(3 + (round >> (4 + hole)) % 2, low, 3.0));
            }
            let slices: Vec<_> = rings.iter().map(Vec::as_slice).collect();
            if check_rings(&slices).is_err() {
                continue;
            }
            valid[slices.len() - 1] += 1;
            let all = rings.concat();
            let joined = join_rings(&all, &slices).expect("the holes can be joined");
            assert_eq!(joined.len(), all.len() + 2 * (rings.len() - 1));
            let corners: Vec<_> = joined.iter().map(|i| all[*i]).collect();
            let triangles = triangulate(&corners).expect("the polygon can be cut");
            assert_eq!(triangles.len(), joined.len() - 2, "{rings:?}");
            let triangles: Vec<_> = triangles.iter().map(|t| t.map(|i| corners[i])).collect();
            assert!(triangles.iter().all(|t| turn(*t) > 0.0), "{rings:?}");
            let area = |ring: &Vec<[f64; 2]>| {
                let sum = edges(ring).map(|[p, q]| p[0] * q[1] - p[1] * q[0]);
                sum.sum::<f64>().abs()
            };
            let expected = area(&rings[0]) - rings[1..].iter().map(area).sum::<f64>();
            let total: f64 = triangles.iter().map(|t| turn(*t)).sum();
            assert_eq!(total, expected, "{rings:?}");
            for _ in 0..20 {
                let p = [0, 1].map(|_| points.range(0.0, 15.0));
                let holders = triangles.iter().filter(|t| surrounds(edges(&t[..]), p));
                let inside = surrounds(slices.iter().flat_map(|ring| edges(ring)), p);
                assert_eq!(holders.count(), usize::from(inside), "{rings:?} {p:?}");
            }
        }
        assert!(valid[1..].iter().all(|n| *n > 300), "{valid:?}");
    }
}
