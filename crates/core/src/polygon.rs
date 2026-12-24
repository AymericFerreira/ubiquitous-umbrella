use std::{cmp::Ordering, collections::VecDeque};

use robust::{orient2d, Coord};

use crate::{
    flat::{edge_point, extent, pick, scale, to_limits, triangle_point, THINNEST},
    shape::check_vertices,
    Shape, ShapeError, Uniform,
};

/// A polygon in 2D, given by its vertices in order. Its boundary is the
/// outline.
///
/// It can be convex or not, and turn in either direction. It has no holes.
#[derive(Debug, Clone, PartialEq)]
pub struct Polygon {
    vertices: Vec<[f64; 2]>,
    /// Share of the outline taken by each edge and the edges before it.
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
        if vertices.len() < 3 {
            return Err(ShapeError::TooFewVertices);
        }
        check_vertices(vertices)?;
        let mut scaled = vertices.to_vec();
        scale(&mut scaled);
        if is_flat(&scaled) {
            return Err(ShapeError::FlatPolygon);
        }
        if touches_itself(&scaled) {
            return Err(ShapeError::SelfIntersectingPolygon);
        }
        // Each simple polygon can be cut, so this error should never happen.
        let triangles = triangulate(&scaled).ok_or(ShapeError::SelfIntersectingPolygon)?;

        let mut edge_limits: Vec<_> = edges(&scaled)
            .map(|[from, to]| (to[0] - from[0]).hypot(to[1] - from[1]))
            .collect();
        to_limits(&mut edge_limits);
        let mut triangle_limits: Vec<_> = triangles
            .iter()
            .map(|t| turn(t.map(|i| scaled[i])))
            .collect();
        to_limits(&mut triangle_limits);
        Ok(Self {
            vertices: vertices.to_vec(),
            edge_limits,
            triangles: triangles.iter().map(|t| t.map(|i| vertices[i])).collect(),
            triangle_limits,
        })
    }

    /// The vertices, in the order that was given.
    pub fn vertices(&self) -> &[[f64; 2]] {
        &self.vertices
    }

    /// For the GPU crate, which must pick the same edge as this crate.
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
}

impl Shape<2> for Polygon {
    /// Large triangles must get more points than small triangles.
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 2] {
        let triangle = self.triangles[pick(&self.triangle_limits, random)];
        triangle_point(triangle, random)
    }

    /// Long edges must get more points than short edges.
    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 2] {
        let i = pick(&self.edge_limits, random);
        let next = if i + 1 == self.vertices.len() {
            0
        } else {
            i + 1
        };
        edge_point([self.vertices[i], self.vertices[next]], random)
    }
}

/// Returns twice the area of a triangle. It is negative when the vertices
/// turn clockwise, and 0 when they are on one line.
///
/// The sign is always right, even with rounding. Without that, a valid
/// polygon could be refused, or cut in a wrong way.
fn turn(triangle: [[f64; 2]; 3]) -> f64 {
    let [a, b, c] = triangle.map(|[x, y]| Coord { x, y });
    orient2d(a, b, c)
}

fn edges(vertices: &[[f64; 2]]) -> impl Iterator<Item = [[f64; 2]; 2]> + '_ {
    let next = vertices.iter().cycle().skip(1);
    vertices.iter().zip(next).map(|(from, to)| [*from, *to])
}

/// Tells if all the vertices are on one line, or too close to it.
fn is_flat(vertices: &[[f64; 2]]) -> bool {
    let start = vertices[0];
    let distance = |p: &[f64; 2]| (p[0] - start[0]).hypot(p[1] - start[1]);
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
fn touches_itself(vertices: &[[f64; 2]]) -> bool {
    let edges: Vec<_> = edges(vertices).collect();
    if edges.iter().any(|[from, to]| from == to) {
        return true;
    }
    let low = |i: usize, axis: usize| edges[i][0][axis].min(edges[i][1][axis]);
    let high = |i: usize, axis: usize| edges[i][0][axis].max(edges[i][1][axis]);
    // Edges sorted from left to right. An edge can only touch the ones that
    // start before its right end. So most pairs are never looked at.
    let mut order: Vec<_> = (0..edges.len()).collect();
    order.sort_by(|i, j| low(*i, 0).total_cmp(&low(*j, 0)));
    let follows = |i: usize, j: usize| j == (i + 1) % edges.len();
    order.iter().enumerate().any(|(place, &i)| {
        order[place + 1..]
            .iter()
            .take_while(|&&j| low(j, 0) <= high(i, 0))
            .filter(|&&j| low(j, 1) <= high(i, 1) && low(i, 1) <= high(j, 1))
            .any(|&j| {
                if follows(i, j) {
                    folds_back(edges[i], edges[j])
                } else if follows(j, i) {
                    folds_back(edges[j], edges[i])
                } else {
                    edges_touch(edges[i], edges[j])
                }
            })
    })
}

/// Cuts a simple polygon into triangles. Returns the vertices of each one.
///
/// An ear is a triangle made of 3 vertices in a row, with no other vertex in
/// it. Each simple polygon has an ear. So cut one off, and start again.
fn triangulate(vertices: &[[f64; 2]]) -> Option<Vec<[usize; 3]>> {
    let n = vertices.len();
    let mut next: Vec<_> = (0..n).map(|i| (i + 1) % n).collect();
    let mut previous: Vec<_> = (0..n).map(|i| (i + n - 1) % n).collect();
    // The leftmost vertex always points out of the polygon. If the outline
    // turns clockwise there, read it backwards.
    // `total_cmp` would be wrong here: it puts -0 before 0.
    let leftmost = (0..n).min_by(|&i, &j| {
        vertices[i]
            .partial_cmp(&vertices[j])
            .unwrap_or(Ordering::Equal)
    })?;
    if turn([previous[leftmost], leftmost, next[leftmost]].map(|i| vertices[i])) < 0.0 {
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
fn holds_a_vertex(triangle: [usize; 3], others: &[usize], vertices: &[[f64; 2]]) -> bool {
    let [a, b, c] = triangle.map(|i| vertices[i]);
    let low = [0, 1].map(|i| a[i].min(b[i]).min(c[i]));
    let high = [0, 1].map(|i| a[i].max(b[i]).max(c[i]));
    others.iter().any(|i| {
        let p = vertices[*i];
        // The box is a fast first check.
        in_box(p, [low, high])
            && !triangle.contains(i)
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
}
