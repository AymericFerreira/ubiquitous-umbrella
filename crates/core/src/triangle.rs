use crate::{batch, math::length, shape::check_vertices, Shape, ShapeError, Uniform};

/// A triangle in 2D, given by its 3 vertices. Its boundary is the outline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Triangle {
    vertices: [[f64; 2]; 3],
    /// Share of the outline taken by the first edge, then by the first two.
    edge_limits: [f64; 2],
}

impl Triangle {
    /// Creates a triangle. The vertices must be finite and not on one line.
    pub fn new(vertices: [[f64; 2]; 3]) -> Result<Self, ShapeError> {
        check_vertices(&vertices)?;
        let edge = |i: usize| {
            let (from, to) = (vertices[i], vertices[(i + 1) % 3]);
            [to[0] - from[0], to[1] - from[1]]
        };
        let edges = [edge(0), edge(1), edge(2)];
        let lengths = edges.map(length);
        let longest = lengths[0].max(lengths[1]).max(lengths[2]);
        // Twice the area, for a triangle scaled to have a longest edge of 1.
        let [a, b] = [edges[0], edges[1]].map(|e| e.map(|v| v / longest));
        let area = (a[0] * b[1] - a[1] * b[0]).abs();
        // Rounding can give a tiny area to points that are on one line.
        // `longest` is 0 for equal points: the area is then not a number.
        if area.is_nan() || area < 1e-14 {
            return Err(ShapeError::FlatTriangle);
        }
        let total: f64 = lengths.iter().sum();
        Ok(Self {
            vertices,
            edge_limits: [lengths[0] / total, (lengths[0] + lengths[1]) / total],
        })
    }

    /// The vertices, in the order that was given.
    pub fn vertices(&self) -> [[f64; 2]; 3] {
        self.vertices
    }

    /// For the GPU crate, which must pick the same edge as this crate.
    #[doc(hidden)]
    pub fn edge_limits(&self) -> [f64; 2] {
        self.edge_limits
    }

    /// Two sides of the triangle make a parallelogram. A point in its wrong
    /// half is turned around the middle, so it lands in the triangle.
    #[inline(always)]
    fn inside(&self, [s, t]: [f64; 2]) -> [f64; 2] {
        let (s, t) = if s + t > 1.0 {
            (1.0 - s, 1.0 - t)
        } else {
            (s, t)
        };
        let [a, b, c] = self.vertices;
        [0, 1].map(|i| a[i] + s * (b[i] - a[i]) + t * (c[i] - a[i]))
    }

    /// Long edges must get more points than short edges.
    #[inline(always)]
    fn on_surface(&self, [pick, t]: [f64; 2]) -> [f64; 2] {
        let edge = self.edge_limits.iter().filter(|l| pick >= **l).count();
        let (from, to) = (self.vertices[edge], self.vertices[(edge + 1) % 3]);
        [0, 1].map(|i| from[i] + t * (to[i] - from[i]))
    }
}

impl Shape<2> for Triangle {
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 2] {
        self.inside(random.units())
    }

    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 2] {
        self.on_surface(random.units())
    }

    fn interior_points(&self, random: &mut Uniform, out: &mut [[f64; 2]]) {
        batch::fill(random, out, |numbers| self.inside(numbers));
    }

    fn surface_points(&self, random: &mut Uniform, out: &mut [[f64; 2]]) {
        batch::fill(random, out, |numbers| self.on_surface(numbers));
    }
}
