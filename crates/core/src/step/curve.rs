//! The curves that end a face, each between two corners.

use super::{
    poly::top,
    surface::{turn_of, Frame},
};
use crate::{
    flat::minus,
    math::{length, sin_cos_turn},
};

type Point = [f64; 3];

/// The highest degree of a free curve.
const DEGREE: usize = 25;

/// A free curve: a B-spline, with or without weights.
#[derive(Clone, Debug)]
pub(super) struct Spline {
    degree: usize,
    /// Each point is multiplied by its weight, and the weight comes last.
    points: Vec<[f64; 4]>,
    knots: Vec<f64>,
}

impl Spline {
    pub fn new(degree: usize, points: &[Point], weights: &[f64], knots: Vec<f64>) -> Option<Self> {
        let is_fine = (1..=DEGREE).contains(&degree)
            && points.len() > degree
            && weights.len() == points.len()
            && knots.len() == points.len() + degree + 1
            && weights.iter().all(|w| *w > 0.0 && w.is_finite())
            && points.iter().flatten().all(|v| v.is_finite())
            && knots.iter().all(|v| v.is_finite())
            && knots.is_sorted()
            && knots[degree] < knots[points.len()];
        let points = points.iter().zip(weights);
        is_fine.then(|| Self {
            degree,
            points: points
                .map(|([x, y, z], w)| [x * w, y * w, z * w, *w])
                .collect(),
            knots,
        })
    }

    fn range(&self) -> [f64; 2] {
        [self.knots[self.degree], self.knots[self.points.len()]]
    }

    /// De Boor's algorithm.
    fn at(&self, u: f64) -> Point {
        let p = self.degree;
        let after = self.knots.partition_point(|knot| *knot <= u);
        let span = after.clamp(p + 1, self.points.len()) - 1;
        let mut d = [[0.0; 4]; DEGREE + 1];
        d[..=p].copy_from_slice(&self.points[span - p..=span]);
        for r in 1..=p {
            for j in (r..=p).rev() {
                let low = self.knots[j + span - p];
                let high = self.knots[j + 1 + span - r];
                let share = if high > low {
                    (u - low) / (high - low)
                } else {
                    0.0
                };
                d[j] = [0, 1, 2, 3].map(|i| (1.0 - share) * d[j - 1][i] + share * d[j][i]);
            }
        }
        let [x, y, z, w] = d[p];
        [x / w, y / w, z / w]
    }

    /// The number of different steps between knots.
    fn spans(&self) -> usize {
        let used = &self.knots[self.degree..=self.points.len()];
        used.windows(2).filter(|pair| pair[0] < pair[1]).count()
    }

    /// Returns the place on the curve that is closest to a point.
    fn closest(&self, p: Point) -> f64 {
        let [low, high] = self.range();
        let steps = 8 * self.spans() * self.degree;
        let place = |i: usize| low + (high - low) * (i as f64 / steps as f64);
        let near = |u: f64| -length(minus(self.at(u), p));
        let best = (0..=steps).fold((0, f64::NEG_INFINITY), |best, i| {
            let value = near(place(i));
            if value > best.1 {
                (i, value)
            } else {
                best
            }
        });
        let around = [best.0.saturating_sub(1), (best.0 + 1).min(steps)].map(place);
        let found = top(around[0], around[1], near);
        // The ends are the usual answer, and they are exact.
        [low, high, found]
            .into_iter()
            .find(|u| near(*u) >= near(found) - 1e-9 * self.size())
            .unwrap_or(found)
    }

    /// About how large the curve is.
    fn size(&self) -> f64 {
        let first = self.at(self.range()[0]);
        let away = |p: &[f64; 4]| length(minus([p[0] / p[3], p[1] / p[3], p[2] / p[3]], first));
        self.points.iter().map(away).fold(0.0, f64::max)
    }
}

#[derive(Clone, Debug)]
pub(super) enum Curve {
    /// The two corners are enough.
    Line,
    /// Also a circle, with two equal sizes.
    Ellipse {
        frame: Frame,
        sizes: [f64; 2],
    },
    Spline(Spline),
}

/// A part of a curve, from one corner to another one.
#[derive(Clone, Debug)]
pub(super) struct Edge {
    curve: Curve,
    corners: [Point; 2],
    /// Where the curve starts, and how far it goes. The second number is
    /// negative when the edge goes against the curve.
    from: f64,
    length: f64,
}

impl Edge {
    /// Creates an edge. `is_along` tells if it goes the same way as the
    /// curve. `is_closed` tells if both corners are the same one.
    pub fn new(curve: Curve, corners: [Point; 2], is_along: bool, is_closed: bool) -> Option<Self> {
        let sign = if is_along { 1.0 } else { -1.0 };
        let (from, length) = match &curve {
            Curve::Line => (0.0, 1.0),
            Curve::Ellipse { frame, sizes } => {
                let [from, to] = corners.map(|p| {
                    let [x, y, _] = frame.to_local(p);
                    turn_of(x / sizes[0], y / sizes[1])
                });
                let way = sign * (to - from);
                let way = if is_closed {
                    1.0
                } else if way < 0.0 {
                    way + 1.0
                } else {
                    way
                };
                (from, sign * way)
            }
            Curve::Spline(spline) => {
                let [low, high] = spline.range();
                let ends = if is_along { [low, high] } else { [high, low] };
                if is_closed {
                    (ends[0], ends[1] - ends[0])
                } else {
                    let [mut from, mut to] = corners.map(|p| spline.closest(p));
                    // On a closed curve, both ends are the same place.
                    if sign * (to - from) <= 0.0 {
                        if from == ends[1] {
                            from = ends[0];
                        }
                        if to == ends[0] {
                            to = ends[1];
                        }
                    }
                    if sign * (to - from) <= 0.0 {
                        return None;
                    }
                    (from, to - from)
                }
            }
        };
        Some(Self {
            curve,
            corners,
            from,
            length,
        })
    }

    pub fn corners(&self) -> [Point; 2] {
        self.corners
    }

    pub fn is_line(&self) -> bool {
        matches!(self.curve, Curve::Line)
    }

    /// The number of parts to look at, so that no turn is missed.
    pub fn steps(&self) -> usize {
        match &self.curve {
            Curve::Line => 8,
            Curve::Ellipse { .. } => 2 + (32.0 * self.length.abs()) as usize,
            Curve::Spline(spline) => (4 * spline.degree * spline.spans()).max(8),
        }
    }

    /// Returns the point at a share of the way, from 0 to 1.
    pub fn at(&self, share: f64) -> Point {
        let u = self.from + share * self.length;
        match &self.curve {
            Curve::Line => {
                let [a, b] = self.corners;
                [0, 1, 2].map(|i| a[i] + share * (b[i] - a[i]))
            }
            Curve::Ellipse { frame, sizes } => {
                let (sin, cos) = sin_cos_turn((u - u.floor()).clamp(0.0, 1.0));
                frame.to_global([sizes[0] * cos, sizes[1] * sin, 0.0])
            }
            Curve::Spline(spline) => spline.at(u),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(p: Point, q: Point) -> bool {
        length(minus(p, q)) < 1e-12
    }

    #[test]
    fn arcs_go_the_right_way() {
        let frame = Frame::new([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]).unwrap();
        let circle = || Curve::Ellipse {
            frame,
            sizes: [1.0; 2],
        };
        let corners = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let short = Edge::new(circle(), corners, true, false).unwrap();
        let long = Edge::new(circle(), corners, false, false).unwrap();
        let half = 0.5f64.sqrt();
        assert!(near(short.at(0.5), [half, half, 0.0]));
        assert!(near(long.at(0.5), [-half, -half, 0.0]));
        assert!(near(long.at(1.0), corners[1]));
        let full = Edge::new(circle(), [corners[0]; 2], true, true).unwrap();
        assert!(near(full.at(0.25), corners[1]));
    }

    #[test]
    fn a_spline_can_be_a_circle_and_a_part_of_it() {
        let w = 0.5f64.sqrt();
        let points = [[1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
        let spline = Spline::new(
            2,
            &points,
            &[1.0, w, 1.0],
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        );
        let spline = spline.unwrap();
        for i in 0..=10 {
            assert!((length(spline.at(f64::from(i) / 10.0)) - 1.0).abs() < 1e-15);
        }
        let (sin, cos) = sin_cos_turn(0.1);
        let corners = [[0.0, 1.0, 0.0], [cos, sin, 0.0]];
        let part = Edge::new(Curve::Spline(spline), corners, false, false).unwrap();
        assert!(near(part.at(0.0), corners[0]));
        assert!(length(minus(part.at(1.0), corners[1])) < 1e-7);
    }
}
