//! The outside of a mesh whose parts can overlap.

use crate::{
    flat::{cross, dot, minus, surrounds, turn},
    repair::{edges_of, sorted, Edge},
    solid::{box_around, Triangle},
    tree::Tree,
    ShapeError, Uniform,
};

/// Two faces that are this close lie on each other, for a size of about 1.
/// This is more than the rounding errors of a turned mesh.
const TOUCHING: f64 = 1e-14;
/// Where another face only touches the sides of a triangle, nothing changes
/// inside it. This is the width of the sides.
const SIDE: f64 = 1e-13;
/// The points to look at, on a triangle that is partly outside.
const TRIAL_POINTS: usize = 16;
/// The most candidates to find the first point of the surface.
const MOST_CANDIDATES: usize = 1 << 20;

/// Makes the triangles of each part agree on their direction.
///
/// Returns the part of each triangle. For each part, it also tells if its
/// triangles were turned: then their direction says nothing about cavities.
pub(crate) fn make_directions_agree(
    triangles: &mut [[usize; 3]],
    vertices: &[[f64; 3]],
) -> Result<(Vec<usize>, Vec<bool>), ShapeError> {
    // The edges of all the triangles, with the same edges together.
    let mut sides: Vec<(Edge, usize, bool)> = Vec::with_capacity(3 * triangles.len());
    for (number, triangle) in triangles.iter().enumerate() {
        let edges = edges_of(*triangle);
        sides.extend(edges.map(|edge| (sorted(edge), number, edge[0] < edge[1])));
    }
    sides.sort_unstable();
    let groups = || sides.chunk_by(|p, q| p.0 == q.0);

    // Neighbors agree when they follow their edge in opposite directions.
    let mut is_turned = vec![false; triangles.len()];
    let sum = |group: &[(Edge, usize, bool)], is_turned: &[bool]| {
        let signs = group.iter().map(
            |(_, i, is_forward)| {
                if *is_forward != is_turned[*i] {
                    1
                } else {
                    -1
                }
            },
        );
        signs.sum::<i32>()
    };
    if groups().any(|group| sum(group, &is_turned) != 0) {
        let mut neighbors = vec![Vec::new(); triangles.len()];
        for group in groups() {
            if let [(_, i, first), (_, j, second)] = *group {
                neighbors[i].push((j, first == second));
                neighbors[j].push((i, first == second));
            }
        }
        let mut is_known = vec![false; triangles.len()];
        for start in 0..triangles.len() {
            let mut waiting = vec![start];
            while let Some(i) = waiting.pop() {
                is_known[i] = true;
                for &(j, is_other_way) in &neighbors[i] {
                    if !is_known[j] {
                        is_known[j] = true;
                        is_turned[j] = is_turned[i] != is_other_way;
                        waiting.push(j);
                    }
                }
            }
        }
        if let Some(group) = groups().find(|group| sum(group, &is_turned) != 0) {
            return Err(ShapeError::UnclearDirections(group[0].0));
        }
    }

    // Two triangles are in the same part when they are the only ones at an
    // edge. At the other edges, join only what is not closed alone.
    let mut parts: Vec<usize> = (0..triangles.len()).collect();
    for group in groups().filter(|group| group.len() == 2) {
        join_parts(&mut parts, group[0].1, group[1].1);
    }
    for group in groups().filter(|group| group.len() > 2) {
        let mut roots: Vec<_> = group
            .iter()
            .map(|side| (part_of(&mut parts, side.1), *side))
            .collect();
        roots.sort_unstable();
        let mut open = roots.chunk_by(|p, q| p.0 == q.0).filter_map(|same| {
            let sides: Vec<_> = same.iter().map(|(_, side)| *side).collect();
            (sum(&sides, &is_turned) != 0).then_some(same[0].0)
        });
        if let Some(first) = open.next() {
            for other in open.collect::<Vec<_>>() {
                join_parts(&mut parts, first, other);
            }
        }
    }
    let parts: Vec<_> = (0..triangles.len())
        .map(|i| part_of(&mut parts, i))
        .collect();

    // Turn a part that was not clear outward: then its volume is positive.
    let mut is_unclear = vec![false; triangles.len()];
    let mut volumes = vec![0.0; triangles.len()];
    // Seen from the part itself, a small part has a small rounding error.
    let starts: Vec<_> = triangles.iter().map(|t| vertices[t[0]]).collect();
    for (i, triangle) in triangles.iter_mut().enumerate() {
        if is_turned[i] {
            triangle.swap(1, 2);
            is_unclear[parts[i]] = true;
        }
        let [a, b, c] = triangle.map(|k| minus(vertices[k], starts[parts[i]]));
        volumes[parts[i]] += dot(a, cross(b, c));
    }
    for (i, triangle) in triangles.iter_mut().enumerate() {
        if is_unclear[parts[i]] && volumes[parts[i]] < 0.0 {
            triangle.swap(1, 2);
        }
    }
    Ok((parts, is_unclear))
}

/// Returns the number of the part of a triangle: the lowest triangle in it.
fn part_of(parts: &mut [usize], mut i: usize) -> usize {
    while parts[i] != i {
        parts[i] = parts[parts[i]];
        i = parts[i];
    }
    i
}

fn join_parts(parts: &mut [usize], i: usize, j: usize) {
    let (i, j) = (part_of(parts, i), part_of(parts, j));
    parts[i.max(j)] = i.min(j);
}

/// The counts just above and just below a point of a triangle, along one axis.
struct Sides {
    above: i32,
    below: i32,
    /// Tells if no triangle with a lower number is at the same place.
    is_first: bool,
}

impl Sides {
    fn is_outside(&self) -> bool {
        (self.above == 0) != (self.below == 0) && self.is_first
    }
}

/// Tells which points of the triangles are on the outside.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Outside {
    triangles: Vec<Triangle>,
    /// At a right angle to each triangle, with a length of 1. It is 0 for a
    /// triangle without an area.
    normals: Vec<[f64; 3]>,
    tree: Tree,
}

/// What is outside of a triangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Share {
    Nothing,
    All,
    /// Its points need a test.
    Part,
}

impl Outside {
    pub(crate) fn new(triangles: &[Triangle]) -> Self {
        let normal = |[a, b, c]: &Triangle| {
            let normal = cross(minus(*b, *a), minus(*c, *a));
            let length = dot(normal, normal).sqrt();
            if length > 0.0 {
                normal.map(|v| v / length)
            } else {
                [0.0; 3]
            }
        };
        Self {
            triangles: triangles.to_vec(),
            normals: triangles.iter().map(normal).collect(),
            tree: Tree::new(triangles.iter().map(|t| box_around(t)).collect()),
        }
    }

    /// Finds what is outside of each triangle. It also checks that the
    /// directions of the parts are clear. `Err` has the number of a triangle
    /// for which they are not.
    pub(crate) fn shares(&self, parts: &[usize], is_unclear: &[bool]) -> Result<Vec<Share>, usize> {
        let mut random = Uniform::new(0, 0);
        // The sign of the count next to the surface of each part.
        let mut signs = vec![0; parts.len()];
        let mut is_free = vec![false; parts.len()];
        let mut shares = Vec::with_capacity(parts.len());
        for (i, &part) in parts.iter().enumerate() {
            if self.is_needle(i) {
                shares.push(Share::Nothing);
                continue;
            }
            let is_mixed = self.is_mixed(i);
            let trials = if is_mixed { TRIAL_POINTS } else { 1 };
            let mut share = Share::Nothing;
            for trial in 0..trials {
                let [a, b, c] = self.triangles[i];
                // The first point is the center.
                let p = if trial == 0 {
                    [0, 1, 2].map(|k| (a[k] + b[k] + c[k]) / 3.0)
                } else {
                    crate::flat::triangle_point([a, b, c], &mut random)
                };
                let sides = self.sides(i, p);
                if sides.is_outside() {
                    share = Share::All;
                }
                let (above, below) = (sides.above, sides.below);
                if (above == 0) != (below == 0) {
                    let sign = (above + below).signum();
                    if signs[part] == -sign {
                        return Err(i);
                    }
                    signs[part] = sign;
                }
                let up = self.normals[i][self.axis(i)] > 0.0;
                is_free[part] |= if up { above == 0 } else { below == 0 };
            }
            shares.push(if is_mixed { Share::Part } else { share });
        }
        // The faces of these parts point outward now. If something else is
        // around all of it, it could be a cavity.
        let is_hidden = |i: &usize| is_unclear[parts[*i]] && !is_free[parts[*i]];
        match (0..parts.len()).find(|i| is_hidden(i) && !self.is_needle(*i)) {
            Some(i) => Err(i),
            None => Ok(shares),
        }
    }

    /// Tells if all the points of a triangle are almost on its sides. Then its
    /// neighbors look like they lie on it. Its area is too small to matter.
    fn is_needle(&self, triangle: usize) -> bool {
        let [a, b, c] = self.triangles[triangle];
        let size = longest_side([a, b, c]);
        dot(self.normals[triangle], cross(minus(b, a), minus(c, a))) <= 2.0 * SIDE * size
    }

    /// Tells if a point of a triangle is on the outside.
    #[inline]
    pub(crate) fn holds(&self, triangle: usize, p: [f64; 3]) -> bool {
        self.sides(triangle, p).is_outside()
    }

    /// The axis that is the closest to a right angle to a triangle.
    #[inline]
    fn axis(&self, triangle: usize) -> usize {
        let [x, y, z] = self.normals[triangle].map(f64::abs);
        if x >= y && x >= z {
            0
        } else if y >= z {
            1
        } else {
            2
        }
    }

    /// Counts the triangles that a line crosses, through a point of a triangle.
    fn sides(&self, triangle: usize, p: [f64; 3]) -> Sides {
        let axis = self.axis(triangle);
        let flat = |q: [f64; 3]| [q[(axis + 1) % 3], q[(axis + 2) % 3]];
        let (mut low, mut high) = (p, p);
        low[axis] = f64::NEG_INFINITY;
        high[axis] = f64::INFINITY;
        let mut above = 0;
        let mut here = 0;
        let mut first = triangle;
        self.tree.for_each_touching([low, high], |i| {
            let corners = self.triangles[i];
            let [a, b, c] = corners.map(flat);
            // The point is on its own triangle, even if rounding moved it.
            if i != triangle && !surrounds([[a, b], [b, c], [c, a]], flat(p)) {
                return;
            }
            let area = turn([a, b, c]);
            let sign = if area > 0.0 { 1 } else { -1 };
            let distance = dot(self.normals[i], minus(p, corners[0]));
            if i == triangle || distance.abs() <= TOUCHING {
                here += sign;
                first = first.min(i);
            } else if (distance > 0.0) != (area > 0.0) {
                above += sign;
            }
        });
        Sides {
            above,
            below: above + here,
            is_first: first == triangle,
        }
    }

    /// Tells if another triangle crosses the inside of a triangle, or ends on
    /// it. If not, all the points of the triangle have the same sides.
    fn is_mixed(&self, triangle: usize) -> bool {
        let corners = self.triangles[triangle];
        let normal = self.normals[triangle];
        let axis = self.axis(triangle);
        let flat = |q: [f64; 3]| [q[(axis + 1) % 3], q[(axis + 2) % 3]];
        let [a, b, c] = corners.map(flat);
        let outline = if turn([a, b, c]) > 0.0 {
            [a, b, c]
        } else {
            [a, c, b]
        };
        let size = longest_side(corners);
        let [low, high] = box_around(&corners);
        let target = [low.map(|v| v - TOUCHING), high.map(|v| v + TOUCHING)];
        let mut is_mixed = false;
        self.tree.for_each_touching(target, |i| {
            if is_mixed || i == triangle {
                return;
            }
            let other = self.triangles[i];
            // Far from a small triangle, its plane is not known well.
            let rounding = TOUCHING * (1.0 + longest_side(other) / size);
            let heights = other.map(|q| {
                let height = dot(normal, minus(q, corners[0]));
                if height.abs() <= rounding {
                    0.0
                } else {
                    height
                }
            });
            // The points of the other triangle that are in this plane.
            let mut ends: Vec<[f64; 2]> = Vec::new();
            for k in 0..3 {
                let (p, q) = (other[k], other[(k + 1) % 3]);
                let (at_p, at_q) = (heights[k], heights[(k + 1) % 3]);
                if at_p == 0.0 {
                    ends.push(flat(p));
                }
                if at_p.min(at_q) < 0.0 && at_p.max(at_q) > 0.0 {
                    let share = at_p / (at_p - at_q);
                    ends.push(flat([0, 1, 2].map(|m| p[m] + share * (q[m] - p[m]))));
                }
            }
            is_mixed = match ends[..] {
                [p, q] => goes_inside(outline, [p, q]),
                [p, q, r] => [[p, q], [q, r], [r, p]]
                    .iter()
                    .any(|edge| goes_inside(outline, *edge)),
                _ => false,
            };
        });
        is_mixed
    }

    /// Makes sure that a search for a point of the surface comes to an end.
    pub(crate) fn has_points(&self, mut candidate: impl FnMut(&mut Uniform) -> bool) -> bool {
        let mut random = Uniform::new(0, 0);
        (0..MOST_CANDIDATES).any(|_| candidate(&mut random))
    }
}

fn longest_side([a, b, c]: Triangle) -> f64 {
    let sides = [minus(b, a), minus(c, b), minus(a, c)];
    sides.iter().map(|s| dot(*s, *s)).fold(0.0, f64::max).sqrt()
}

/// Tells if an edge has a part inside a triangle, away from its sides. The
/// triangle turns counterclockwise.
fn goes_inside([a, b, c]: [[f64; 2]; 3], [from, to]: [[f64; 2]; 2]) -> bool {
    let (mut start, mut end) = (0.0f64, 1.0f64);
    for [p, q] in [[a, b], [b, c], [c, a]] {
        let along = [q[0] - p[0], q[1] - p[1]];
        let length = (along[0] * along[0] + along[1] * along[1]).sqrt();
        let inside =
            |v: [f64; 2]| (along[0] * (v[1] - p[1]) - along[1] * (v[0] - p[0])) / length - SIDE;
        let (at_start, at_end) = (inside(from), inside(to));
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
