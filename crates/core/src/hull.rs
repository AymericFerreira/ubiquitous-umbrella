//! The convex hull of points in 3D.

use std::collections::HashMap;

use robust::{orient3d, Coord3D};

use crate::flat::{cross, dot, extent, minus, THINNEST};

/// Points between -2 and 2 have a rounding error of this size. Points in one
/// plane can look this thick.
const ROUNDING: f64 = 2e-15;

/// A triangle of the hull. Seen from outside, its corners turn
/// counterclockwise.
struct Face {
    corners: [usize; 3],
    /// The face on the other side of each edge. Edge i starts at corner i.
    neighbors: [usize; 3],
    /// Points that see this face from outside. Each point is in one list only.
    outside: Vec<usize>,
    is_removed: bool,
    /// The last step that looked at this face.
    step: usize,
}

impl Face {
    fn new(corners: [usize; 3], neighbors: [usize; 3]) -> Self {
        Self {
            corners,
            neighbors,
            outside: Vec::new(),
            is_removed: false,
            step: 0,
        }
    }
}

/// Returns 6 times the volume between a triangle and a point. It is positive
/// when the point is outside, if the corners turn counterclockwise there. The
/// sign is always right.
pub(crate) fn height(triangle: [[f64; 3]; 3], p: [f64; 3]) -> f64 {
    let [a, b, c] = triangle.map(|[x, y, z]| Coord3D { x, y, z });
    let [x, y, z] = p;
    -orient3d(a, b, c, Coord3D { x, y, z })
}

/// Returns the triangles of the convex hull of points between -2 and 2, or
/// nothing when the points are too close to one plane.
///
/// This is the quickhull method. It starts from a tetrahedron, and adds the
/// points one by one. The faces that a new point sees are replaced by a cone
/// from their border to the point. Points that see no face are inside the
/// hull, or on it.
///
/// The test "does this point see this face" is exact. So points in one plane
/// or on one line need no special case.
pub(crate) fn convex_hull(points: &[[f64; 3]]) -> Option<Vec<[usize; 3]>> {
    let sees = |p: usize, corners: [usize; 3]| height(corners.map(|i| points[i]), points[p]);
    let mut faces = first_faces(points)?;
    for p in 0..points.len() {
        if let Some(face) = faces.iter_mut().find(|f| sees(p, f.corners) > 0.0) {
            face.outside.push(p);
        }
    }

    let mut to_do: Vec<_> = (0..faces.len()).collect();
    let mut step = 0;
    while let Some(start) = to_do.pop() {
        if faces[start].is_removed {
            continue;
        }
        let corners = faces[start].corners;
        let far = |p: &&usize| sees(**p, corners);
        let farthest = faces[start].outside.iter();
        let Some(&eye) = farthest.max_by(|p, q| far(p).total_cmp(&far(q))) else {
            continue;
        };

        // Walk over all the faces that the new point sees.
        step += 1;
        let mut border = Vec::new();
        let mut waiting = Vec::new();
        let mut visible = vec![start];
        faces[start].is_removed = true;
        let mut place = 0;
        while place < visible.len() {
            let current = visible[place];
            place += 1;
            waiting.append(&mut faces[current].outside);
            let Face {
                corners, neighbors, ..
            } = faces[current];
            for i in 0..3 {
                let next = neighbors[i];
                if faces[next].step != step && !faces[next].is_removed {
                    faces[next].step = step;
                    if sees(eye, faces[next].corners) > 0.0 {
                        faces[next].is_removed = true;
                        visible.push(next);
                    }
                }
                if !faces[next].is_removed {
                    border.push((corners[i], corners[(i + 1) % 3], next));
                }
            }
        }

        // The border is a closed line. So one new face starts at each corner.
        let first = faces.len();
        let starts: HashMap<_, _> = border
            .iter()
            .enumerate()
            .map(|(i, (from, _, _))| (*from, first + i))
            .collect();
        let ends: HashMap<_, _> = border
            .iter()
            .enumerate()
            .map(|(i, (_, to, _))| (*to, first + i))
            .collect();
        for &(from, to, behind) in &border {
            let new = faces.len();
            let edge = faces[behind].corners.iter().position(|c| *c == to)?;
            faces[behind].neighbors[edge] = new;
            let neighbors = [behind, *starts.get(&to)?, *ends.get(&from)?];
            faces.push(Face::new([from, to, eye], neighbors));
            to_do.push(new);
        }
        // A point that saw a removed face, and that is outside the new hull,
        // sees at least one of the new faces.
        for p in waiting {
            if let Some(face) = faces[first..].iter_mut().find(|f| sees(p, f.corners) > 0.0) {
                face.outside.push(p);
            }
        }
    }
    let kept = faces.iter().filter(|face| !face.is_removed);
    Some(kept.map(|face| face.corners).collect())
}

/// Returns the faces of a large tetrahedron between 4 of the points.
fn first_faces(points: &[[f64; 3]]) -> Option<Vec<Face>> {
    let farthest = |distance: &dyn Fn([f64; 3]) -> f64| {
        (0..points.len()).max_by(|&i, &j| distance(points[i]).total_cmp(&distance(points[j])))
    };
    let square = |v| dot(v, v);
    let a = farthest(&|p| -p[0])?;
    let b = farthest(&|p| square(minus(p, points[a])))?;
    let ab = minus(points[b], points[a]);
    let c = farthest(&|p| square(cross(ab, minus(p, points[a]))))?;
    let volume = |p| height([a, b, c].map(|i| points[i]), p);
    let d = farthest(&|p| volume(p).abs())?;

    let base = square(cross(ab, minus(points[c], points[a]))).sqrt();
    let size = extent(points);
    let thinnest = THINNEST * size + ROUNDING;
    if base <= thinnest * square(ab).sqrt() || volume(points[d]).abs() <= thinnest * base {
        return None;
    }
    // The last point must be inside, seen from the first face.
    let [b, c] = if volume(points[d]) > 0.0 {
        [c, b]
    } else {
        [b, c]
    };
    Some(vec![
        Face::new([a, b, c], [1, 2, 3]),
        Face::new([b, a, d], [0, 3, 2]),
        Face::new([c, b, d], [0, 1, 3]),
        Face::new([a, c, d], [0, 2, 1]),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Uniform;

    fn six_volumes(points: &[[f64; 3]], hull: &[[usize; 3]]) -> f64 {
        let volume = |t: &[usize; 3]| height(t.map(|i| points[i]), points[hull[0][0]]);
        hull.iter().map(|t| -volume(t)).sum()
    }

    /// Checks that the hull is closed, and that no point is outside.
    fn check(points: &[[f64; 3]], hull: &[[usize; 3]]) {
        let mut edges: Vec<_> = hull
            .iter()
            .flat_map(|t| [0, 1, 2].map(|i| (t[i], t[(i + 1) % 3])))
            .collect();
        edges.sort_unstable();
        assert!(edges.windows(2).all(|pair| pair[0] != pair[1]));
        assert!(edges
            .iter()
            .all(|(from, to)| edges.binary_search(&(*to, *from)).is_ok()));
        for triangle in hull {
            let corners = triangle.map(|i| points[i]);
            assert!(points.iter().all(|p| height(corners, *p) <= 0.0));
        }
    }

    /// Small grids give many points in one plane, on one line, and repeated.
    #[test]
    fn hulls_of_small_grids_are_right() {
        let mut random = Uniform::new(1, 0);
        let mut solid = 0;
        for round in 0..4_000 {
            let side = f64::from(2 + round % 4);
            let points: Vec<_> = (0..4 + round % 40)
                .map(|_| [0, 1, 2].map(|_| random.range(0.0, side).floor() / 4.0))
                .collect();
            let is_flat = {
                let from = |i: usize| minus(points[i], points[0]);
                (1..points.len()).all(|i| {
                    (1..i).all(|j| (1..j).all(|k| dot(from(i), cross(from(j), from(k))) == 0.0))
                })
            };
            let hull = convex_hull(&points);
            assert_eq!(hull.is_none(), is_flat, "{points:?}");
            if let Some(hull) = hull {
                solid += 1;
                check(&points, &hull);
                assert!(six_volumes(&points, &hull) > 0.0);
            }
        }
        assert!(solid > 2_000, "only {solid} solids");
    }

    #[test]
    fn a_full_grid_gives_a_cube() {
        let grid: Vec<_> = (0..1000)
            .map(|i| [i / 100, i / 10 % 10, i % 10].map(|v| f64::from(v) / 9.0))
            .collect();
        let hull = convex_hull(&grid).unwrap();
        check(&grid, &hull);
        assert!((six_volumes(&grid, &hull) - 6.0).abs() < 1e-12);
    }

    /// After a rotation, rounding puts the points of a side a little in front
    /// of it, or a little behind it.
    #[test]
    fn sides_can_be_almost_flat() {
        for round in 1..40 {
            let (sin, cos) = f64::from(round).sin_cos();
            let away = f64::from(round % 4) / 4.0;
            let points: Vec<_> = (0..343)
                .map(|i| {
                    let [x, y, z] = [i / 49, i / 7 % 7, i % 7].map(|v| f64::from(v) / 12.0);
                    let (x, y) = (cos * x - sin * y, sin * x + cos * y);
                    let (y, z) = (cos * y - sin * z, sin * y + cos * z);
                    [x + away, y + away, z + away]
                })
                .collect();
            let hull = convex_hull(&points).unwrap();
            check(&points, &hull);
            assert!((six_volumes(&points, &hull) - 0.75).abs() < 1e-12);
        }
    }
}
