use crate::{
    even::{self, Part},
    flat::{
        edge_point, extent, mix, pick, scale, to_limits, triangle_area, triangle_point, THINNEST,
    },
    shape::check_vertices,
    Shape, ShapeError, Uniform,
};

/// A flat triangle in 3D space, given by its 3 vertices.
///
/// Its interior is its area. Its boundary is the outline, like for the 2D
/// `Triangle`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Triangle3D {
    vertices: [[f64; 3]; 3],
    /// Share of the outline taken by each edge and the edges before it.
    edge_limits: [f64; 3],
}

impl Triangle3D {
    /// Creates a triangle. The vertices must be finite and not on one line.
    pub fn new(vertices: [[f64; 3]; 3]) -> Result<Self, ShapeError> {
        check_vertices(&vertices)?;
        let mut scaled = vertices;
        scale(&mut scaled);
        let size = extent(&scaled);
        if triangle_area(scaled) <= THINNEST * size * size {
            return Err(ShapeError::FlatTriangle);
        }
        let mut edge_limits = [0, 1, 2].map(|i| {
            let (from, to) = (scaled[i], scaled[(i + 1) % 3]);
            let [x, y, z] = [0, 1, 2].map(|axis| to[axis] - from[axis]);
            x.hypot(y).hypot(z)
        });
        to_limits(&mut edge_limits);
        Ok(Self {
            vertices,
            edge_limits,
        })
    }

    /// The vertices, in the order that was given.
    pub fn vertices(&self) -> [[f64; 3]; 3] {
        self.vertices
    }

    /// For the GPU crate, which must pick the same edge as this crate.
    #[doc(hidden)]
    pub fn edge_limits(&self) -> [f64; 3] {
        self.edge_limits
    }
}

impl Shape<3> for Triangle3D {
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 3] {
        triangle_point(self.vertices, random)
    }

    /// Long edges must get more points than short edges.
    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 3] {
        let edge = pick(&self.edge_limits, random);
        edge_point([self.vertices[edge], self.vertices[(edge + 1) % 3]], random)
    }

    fn fill_interior_even(&self, out: &mut [[f64; 3]], seed: u64) {
        even::fill(out, seed, Part::Interior, |[u, v, _]| {
            even::triangle_point(self.vertices, [u, v])
        });
    }

    fn fill_surface_even(&self, out: &mut [[f64; 3]], seed: u64) {
        even::fill(out, seed, Part::Surface, |[u, _, _]| {
            let (edge, t) = even::pick(&self.edge_limits, u);
            mix(self.vertices[edge], [self.vertices[(edge + 1) % 3]], [t])
        });
    }
}
