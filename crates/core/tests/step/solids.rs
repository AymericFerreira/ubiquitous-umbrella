//! Solids for the STEP files, each one written in all the ways that CAD
//! programs use.

use crate::writer::{axes, cross, Axes, Curve, Edge, Loop, Point, Surface, Writer};

const O: Point = [0.0; 3];
const X: Point = [1.0, 0.0, 0.0];
const Y: Point = [0.0, 1.0, 0.0];
const Z: Point = [0.0, 0.0, 1.0];
const DOWN: Point = [0.0, 0.0, -1.0];

fn at(height: f64) -> Point {
    [0.0, 0.0, height]
}

fn ring(edge: Edge, way: bool) -> Loop {
    Loop::Edges(vec![(edge, way)])
}

/// A circle around the z axis, from its point on the x axis.
fn circle(w: &mut Writer, radius: f64, height: f64, spline: bool) -> Edge {
    let start = [radius, 0.0, height];
    let place = axes(at(height), Z, X);
    let curve = if spline {
        Curve::SplineCircle(place, radius)
    } else {
        Curve::Circle(place, radius)
    };
    w.edge(start, start, curve)
}

/// How the side of a round solid is cut into faces.
#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    /// One face with an edge that is used twice.
    Seam,
    /// One face with two borders.
    Rings,
    /// Two faces.
    Halves,
    /// Two borders that are B-splines.
    Splines,
}

/// A solid between two heights, with a radius for each one. The top can be a
/// tip, with the radius 0.
pub fn round(w: &mut Writer, radii: [f64; 2], heights: [f64; 2], side: Side) -> Vec<usize> {
    let [r, q] = radii;
    let [low, high] = heights;
    let surface = if r == q {
        Surface::Cylinder(axes(at(0.3), Z, Y), r)
    } else {
        // In STEP, a cone grows along its axis.
        let angle = ((r - q) / (high - low)).atan();
        Surface::Cone(axes(at(low), DOWN, X), r, angle)
    };
    let out = [Surface::Plane(at(low), DOWN), Surface::Plane(at(high), Z)];
    let mut faces = Vec::new();
    if side == Side::Halves {
        let [a, b] = [r, -r].map(|x| [x, 0.0, low]);
        let [c, d] = [q, -q].map(|x| [x, 0.0, high]);
        let [bottom, top] = [(r, low), (q, high)].map(|(radius, z)| {
            let [p, m] = [[radius, 0.0, z], [-radius, 0.0, z]];
            let curve = Curve::Circle(axes(at(z), Z, X), radius);
            [w.edge(p, m, curve), w.edge(m, p, curve)]
        });
        let up = [w.edge(a, c, Curve::Line), w.edge(b, d, Curve::Line)];
        for i in 0..2 {
            let edges = vec![
                (bottom[i], true),
                (up[1 - i], true),
                (top[i], false),
                (up[i], false),
            ];
            faces.push(w.face(surface, true, &[Loop::Edges(edges)]));
        }
        let border = bottom.iter().rev().map(|edge| (*edge, false)).collect();
        faces.push(w.face(out[0], true, &[Loop::Edges(border)]));
        let border = top.iter().map(|edge| (*edge, true)).collect();
        faces.push(w.face(out[1], true, &[Loop::Edges(border)]));
        return faces;
    }
    let bottom = circle(w, r, low, side == Side::Splines);
    let is_tip = q == 0.0;
    let top = (!is_tip).then(|| circle(w, q, high, side == Side::Splines));
    let loops = if side == Side::Seam {
        let seam = w.edge([r, 0.0, low], [q, 0.0, high], Curve::Line);
        let mut edges = vec![(bottom, true), (seam, true)];
        edges.extend(top.map(|top| (top, false)));
        edges.push((seam, false));
        vec![Loop::Edges(edges)]
    } else {
        let end = top.map_or(Loop::Corner(at(high)), |top| ring(top, false));
        vec![ring(bottom, true), end]
    };
    faces.push(w.face(surface, true, &loops));
    faces.push(w.face(out[0], true, &[ring(bottom, false)]));
    if let Some(top) = top {
        faces.push(w.face(out[1], true, &[ring(top, true)]));
    }
    faces
}

/// A cylinder with the radius 1, from z = 0 to the plane z = 1 + x / 2.
pub fn slanted_cut(w: &mut Writer) -> Vec<usize> {
    let bottom = circle(w, 1.0, 0.0, false);
    let slope = 5f64.sqrt();
    let long = [2.0 / slope, 0.0, 1.0 / slope];
    let up = [-1.0 / slope, 0.0, 2.0 / slope];
    let start = [1.0, 0.0, 1.5];
    let ellipse = Curve::Ellipse(axes(at(1.0), up, long), [slope / 2.0, 1.0]);
    let top = w.edge(start, start, ellipse);
    vec![
        w.face(
            Surface::Cylinder(axes(O, Z, X), 1.0),
            true,
            &[ring(bottom, true), ring(top, false)],
        ),
        w.face(Surface::Plane(O, DOWN), true, &[ring(bottom, false)]),
        w.face(Surface::Plane(start, up), true, &[ring(top, true)]),
    ]
}

/// A whole ball in one face, with an edge from pole to pole or without edges.
pub fn ball(w: &mut Writer, center: Point, radius: f64, seam: bool, is_out: bool) -> Vec<usize> {
    let pole = |side: f64| [center[0], center[1], center[2] + side * radius];
    let border = if seam {
        let half = Curve::Circle(axes(center, [0.0, -1.0, 0.0], DOWN), radius);
        let seam = w.edge(pole(-1.0), pole(1.0), half);
        Loop::Edges(vec![(seam, true), (seam, false)])
    } else {
        Loop::Corner(pole(1.0))
    };
    let surface = Surface::Sphere(axes(center, Z, X), radius);
    vec![w.face(surface, is_out, &[border])]
}

/// The half of a ball above z = 0. The poles of its surface can be anywhere.
pub fn dome(w: &mut Writer, axis: Point) -> Vec<usize> {
    let border = circle(w, 1.0, 0.0, false);
    let x = if axis == Y { Z } else { cross(Y, axis) };
    let surface = Surface::Sphere(axes(O, axis, x), 1.0);
    vec![
        w.face(surface, true, &[ring(border, true)]),
        w.face(Surface::Plane(O, DOWN), true, &[ring(border, false)]),
    ]
}

/// The part of a ball where x, y and z are above 0.
pub fn eighth(w: &mut Writer) -> Vec<usize> {
    let corners = [X, Y, Z];
    let arcs = [0, 1, 2].map(|i| {
        let (a, b) = (corners[i], corners[(i + 1) % 3]);
        w.edge(a, b, Curve::Circle(axes(O, cross(a, b), a), 1.0))
    });
    let rays = corners.map(|p| w.edge(O, p, Curve::Line));
    let round = Loop::Edges(arcs.map(|arc| (arc, true)).to_vec());
    let mut faces = vec![w.face(Surface::Sphere(axes(O, Z, X), 1.0), true, &[round])];
    for i in 0..3 {
        let j = (i + 1) % 3;
        let border = vec![(rays[j], true), (arcs[i], false), (rays[i], false)];
        let out = corners[(i + 2) % 3].map(|v| -v);
        faces.push(w.face(Surface::Plane(O, out), true, &[Loop::Edges(border)]));
    }
    faces
}

/// The circle of the tube at the angle 0 or at the half turn.
fn tube(w: &mut Writer, side: f64) -> Edge {
    let start = [2.5 * side, 0.0, 0.0];
    let place = axes([2.0 * side, 0.0, 0.0], [0.0, -side, 0.0], [side, 0.0, 0.0]);
    w.edge(start, start, Curve::Circle(place, 0.5))
}

const TORUS: Surface = Surface::Torus(
    Axes {
        origin: O,
        z: Z,
        x: X,
    },
    2.0,
    0.5,
);

/// A whole torus in one face.
pub fn torus(w: &mut Writer) -> Vec<usize> {
    let long = circle(w, 2.5, 0.0, false);
    let short = tube(w, 1.0);
    let edges = vec![(long, true), (short, true), (long, false), (short, false)];
    vec![w.face(TORUS, true, &[Loop::Edges(edges)])]
}

/// The half of a torus where y is above 0.
pub fn half_torus(w: &mut Writer) -> Vec<usize> {
    let (first, last) = (tube(w, 1.0), tube(w, -1.0));
    let cut = Surface::Plane(O, [0.0, -1.0, 0.0]);
    vec![
        w.face(TORUS, true, &[ring(first, false), ring(last, true)]),
        w.face(cut, true, &[ring(first, true)]),
        w.face(cut, true, &[ring(last, false)]),
    ]
}

/// The top or the bottom half of a torus. Its borders go along the ring.
pub fn sliced_torus(w: &mut Writer) -> Vec<usize> {
    let (outer, inner) = (circle(w, 2.5, 0.0, false), circle(w, 1.5, 0.0, false));
    let bottom = Surface::Plane(O, DOWN);
    vec![
        w.face(TORUS, true, &[ring(outer, true), ring(inner, false)]),
        w.face(bottom, true, &[ring(outer, false), ring(inner, true)]),
    ]
}

/// A box from `low` to `high`. It can have a round hole along the z axis.
pub fn cuboid(w: &mut Writer, low: Point, high: Point, hole: Option<f64>) -> Vec<usize> {
    let corner = |i: usize| [0, 1, 2].map(|a| if i >> a & 1 == 1 { high[a] } else { low[a] });
    let mut edges = Vec::new();
    for a in 0..8usize {
        for axis in 0..3 {
            let b = a | 1 << axis;
            if a != b {
                edges.push(([a, b], w.edge(corner(a), corner(b), Curve::Line)));
            }
        }
    }
    let find = |a: usize, b: usize| {
        let found = edges.iter().find(|(e, _)| *e == [a.min(b), a.max(b)]);
        (found.unwrap().1, a < b)
    };
    let rings = hole.map(|r| (r, [low[2], high[2]].map(|z| circle(w, r, z, false))));
    let mut faces = Vec::new();
    for axis in 0..3 {
        let (u, v) = (1 << ((axis + 1) % 3), 1 << ((axis + 2) % 3));
        for side in 0..2 {
            let base = side << axis;
            let mut around = [base, base | u, base | u | v, base | v];
            if side == 0 {
                around.reverse();
            }
            let border = (0..4).map(|i| find(around[i], around[(i + 1) % 4]));
            let mut loops = vec![Loop::Edges(border.collect())];
            if let (2, Some((_, rings))) = (axis, &rings) {
                loops.push(ring(rings[side], side == 0));
            }
            let mut out = [0.0; 3];
            out[axis] = if side == 1 { 1.0 } else { -1.0 };
            faces.push(w.face(Surface::Plane(corner(base), out), true, &loops));
        }
    }
    if let Some((r, [bottom, top])) = rings {
        let surface = Surface::Cylinder(axes(O, Z, X), r);
        faces.push(w.face(surface, false, &[ring(bottom, false), ring(top, true)]));
    }
    faces
}
