//! Repairs for damaged meshes. The user must ask for each one.

use std::collections::BTreeMap;

use crate::{
    flat::{dot, minus},
    tree::Tree,
    ShapeError,
};

/// Repairs and rules for [`Mesh::with_options`](crate::Mesh::with_options).
///
/// Without any option, the result is the same as with
/// [`Mesh::new`](crate::Mesh::new). The repairs are done in this order: join
/// the corners, close the holes, and then fill the overlaps.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[must_use]
pub struct MeshOptions {
    pub(crate) join_distance: Option<f64>,
    pub(crate) closes_holes: bool,
    pub(crate) fills_overlaps: bool,
}

impl MeshOptions {
    pub fn new() -> Self {
        Self::default()
    }

    /// Closes cracks: vertices that are not farther apart than `distance`
    /// become one vertex.
    ///
    /// - The new vertex is at the place of the one with the lowest number.
    /// - All the vertices of a group must be this close to each other. A chain
    ///   of close vertices that is longer than the distance is an error.
    /// - A face that has fewer than 3 different vertices left is removed.
    /// - Two faces that get the same vertices are an error, because a part of
    ///   the mesh is thinner than the distance. Only
    ///   [`fill_overlaps`](Self::fill_overlaps) accepts them.
    /// - Where the mesh is still open, a vertex that is this close to an open
    ///   edge is put into this edge. This closes a crack between one long edge
    ///   and several short ones.
    ///
    /// Use a distance much smaller than the smallest detail of the mesh.
    pub fn join_corners(mut self, distance: f64) -> Self {
        self.join_distance = Some(distance);
        self
    }

    /// Closes holes with new faces. **This is a guess**: nothing in the mesh
    /// tells what was there.
    ///
    /// The rule is: follow the open edges, always to the vertex with the
    /// lowest number. When the way comes back to a vertex, the edges since then
    /// are one hole. Look at this hole from its front, and cut it into
    /// triangles between its own vertices. No vertex is added, so a hole in a
    /// round surface gets a lid that is almost flat.
    ///
    /// The new faces are also a part of the surface.
    pub fn close_holes(mut self) -> Self {
        self.closes_holes = true;
        self
    }

    /// The solid is all that any part covers. Without this, the space that two
    /// parts share is outside.
    ///
    /// The surface is then only the outside. The faces inside another part get
    /// no points, and faces that lie on each other count once.
    ///
    /// A line from a point to far away crosses the faces. Each one counts +1 or
    /// -1, for the direction it is crossed. The point is inside when the sum is
    /// not 0. So here the direction of the faces matters:
    ///
    /// - The faces of a part must all point outward, or all inward.
    /// - A part inside another one is a **cavity** when its faces point the
    ///   other way. When they point the same way, it changes nothing.
    /// - If the faces of a part do not agree, they are turned to agree. But
    ///   when this part is inside another one, nothing tells if it is a cavity.
    ///   Then it is an error.
    /// - A part that is inside out and crosses another part is an error.
    ///
    /// The mesh must be closed. If not, [`Mesh::with_options`] gives an error,
    /// and not only the interior: without an inside, there is no outside.
    ///
    /// [`Mesh::with_options`]: crate::Mesh::with_options
    pub fn fill_overlaps(mut self) -> Self {
        self.fills_overlaps = true;
        self
    }
}

type Point = [f64; 3];

/// An edge, with the lower vertex number first.
pub(crate) type Edge = [usize; 2];

pub(crate) fn edges_of([a, b, c]: [usize; 3]) -> [Edge; 3] {
    [[a, b], [b, c], [c, a]]
}

pub(crate) fn sorted([from, to]: Edge) -> Edge {
    [from.min(to), from.max(to)]
}

/// Returns the edges that belong to an odd number of triangles.
pub(crate) fn open_edges(triangles: &[[usize; 3]]) -> Vec<Edge> {
    let all = triangles.iter().flat_map(|t| edges_of(*t).map(sorted));
    let mut all: Vec<_> = all.collect();
    all.sort_unstable();
    all.chunk_by(|p, q| p == q)
        .filter(|group| !group.len().is_multiple_of(2))
        .map(|group| group[0])
        .collect()
}

/// Joins vertices that are close to each other. `used` are different places,
/// in order. Returns the new number of each vertex: the lowest one of its
/// group.
pub(crate) fn join(
    vertices: &[Point],
    used: &[usize],
    distance: f64,
) -> Result<Vec<usize>, ShapeError> {
    let tree = Tree::new(used.iter().map(|i| [vertices[*i]; 2]).collect());
    let near = |i: usize| {
        let p = vertices[i];
        let mut near = Vec::new();
        let target = [p.map(|v| v - distance), p.map(|v| v + distance)];
        tree.for_each_touching(target, |k| {
            let apart = minus(vertices[used[k]], p);
            if dot(apart, apart) <= distance * distance {
                near.push(used[k]);
            }
        });
        near.sort_unstable();
        near
    };

    let mut group: Vec<Option<usize>> = vec![None; vertices.len()];
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for &i in used {
        let near = near(i);
        let Some(first) = group[i] else {
            // A close vertex can be in another group already. Its first vertex
            // is too far away from this one.
            if let Some(other) = near.iter().find_map(|j| group[*j]) {
                return Err(ShapeError::LongChain([other, i]));
            }
            for &j in &near {
                group[j] = Some(i);
            }
            groups.insert(i, near);
            continue;
        };
        let all = &groups[&first];
        if let Some(other) = near.iter().find(|j| !all.contains(j)) {
            return Err(ShapeError::LongChain([first, *other]));
        }
        if let Some(other) = all.iter().find(|j| !near.contains(j)) {
            return Err(ShapeError::LongChain([i, *other]));
        }
    }
    let number = |(i, first): (usize, &Option<usize>)| first.unwrap_or(i);
    Ok(group.iter().enumerate().map(number).collect())
}

/// Puts vertices into the open edges that they are close to. The triangles of
/// such an edge are cut.
pub(crate) fn cut_open_edges(triangles: &mut Vec<[usize; 3]>, vertices: &[Point], distance: f64) {
    let open = open_edges(triangles);
    let mut ends: Vec<_> = open.iter().flatten().copied().collect();
    ends.sort_unstable();
    ends.dedup();
    let tree = Tree::new(ends.iter().map(|i| [vertices[*i]; 2]).collect());

    // The vertices in each edge, with their place from its start to its end.
    let mut inner: BTreeMap<Edge, Vec<(f64, usize)>> = BTreeMap::new();
    for edge in open {
        let [from, to] = edge.map(|i| vertices[i]);
        let along = minus(to, from);
        let square = dot(along, along);
        let low = [0, 1, 2].map(|i| from[i].min(to[i]) - distance);
        let high = [0, 1, 2].map(|i| from[i].max(to[i]) + distance);
        let mut found = Vec::new();
        tree.for_each_touching([low, high], |k| {
            let number = ends[k];
            let away = minus(vertices[number], from);
            let place = dot(away, along) / square;
            let away = [0, 1, 2].map(|i| away[i] - place * along[i]);
            let is_close = dot(away, away) <= distance * distance;
            if !edge.contains(&number) && 0.0 < place && place < 1.0 && is_close {
                found.push((place, number));
            }
        });
        if !found.is_empty() {
            found.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.cmp(&q.1)));
            inner.insert(edge, found);
        }
    }
    if inner.is_empty() {
        return;
    }

    let mut waiting = std::mem::take(triangles);
    waiting.reverse();
    while let Some(triangle) = waiting.pop() {
        let [a, b, c] = triangle;
        // A fan from the opposite corner to all the parts of the edge.
        let fan = [[a, b, c], [b, c, a], [c, a, b]]
            .into_iter()
            .find_map(|[from, to, top]| {
                let found = inner.get(&sorted([from, to]))?;
                let mut line: Vec<_> = found.iter().map(|(_, i)| *i).collect();
                line.retain(|i| *i != top);
                if line.is_empty() {
                    return None;
                }
                if from > to {
                    line.reverse();
                }
                line.insert(0, from);
                line.push(to);
                let parts = line.windows(2).map(|part| [part[0], part[1], top]);
                Some(parts.collect::<Vec<_>>())
            });
        match fan {
            Some(fan) => waiting.extend(fan),
            None => triangles.push(triangle),
        }
    }
}

/// Finds the holes: closed ways along the open edges. Each one goes against
/// the direction of the triangles next to it, like a neighbor does.
pub(crate) fn holes(triangles: &[[usize; 3]]) -> Vec<Vec<usize>> {
    let mut neighbors: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for [from, to] in open_edges(triangles) {
        neighbors.entry(from).or_default().push(to);
        neighbors.entry(to).or_default().push(from);
    }
    // The last one is taken first.
    for list in neighbors.values_mut() {
        list.sort_unstable_by(|p, q| q.cmp(p));
    }
    let mut directions: Vec<_> = triangles.iter().flat_map(|t| edges_of(*t)).collect();
    directions.sort_unstable();

    let mut holes = Vec::new();
    let starts: Vec<_> = neighbors.keys().copied().collect();
    for start in starts {
        // Each vertex has an even number of open edges. So the way can always
        // go on, until it is back at the start and all the edges are used.
        let mut way = vec![start];
        while let Some(&current) = way.last() {
            let Some(next) = neighbors.get_mut(&current).and_then(Vec::pop) else {
                break;
            };
            if let Some(list) = neighbors.get_mut(&next) {
                list.retain(|i| *i != current);
            }
            let Some(place) = way.iter().position(|i| *i == next) else {
                way.push(next);
                continue;
            };
            let mut hole = way.split_off(place);
            way.push(next);
            let same_way = (0..hole.len())
                .filter(|&i| {
                    let edge = [hole[i], hole[(i + 1) % hole.len()]];
                    directions.binary_search(&edge).is_ok()
                })
                .count();
            if 2 * same_way > hole.len() {
                hole.reverse();
            }
            holes.push(hole);
        }
    }
    holes
}
