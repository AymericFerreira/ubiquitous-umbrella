use crate::{
    batch,
    even::{self, Part},
    flat::{
        dot, extent, in_triangle, minus, mix, on_edge, part_at, scale, to_limits, triangle_area,
        THINNEST,
    },
    math::length,
    region::{box_around, edge_length, edges_of, triangle_size, unit},
    shape::check_vertices,
    Region, Shape, ShapeError, Uniform,
};

/// A flat triangle in 3D space, given by its 3 vertices.
///
/// Its interior is its area. Its boundary is the outline, like for the 2D
/// `Triangle`.
///
/// It has no thickness. So [`Region::contains`] is false for every point, also
/// for the points that [`Shape::sample_interior`] gives. And it cannot be a
/// part of a [`Combined`](crate::Combined) shape.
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
            length(minus(to, from))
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

    #[inline(always)]
    fn inside(&self, numbers: [f64; 2]) -> [f64; 3] {
        in_triangle(self.vertices, numbers)
    }

    /// Long edges must get more points than short edges.
    #[inline(always)]
    fn on_surface(&self, [pick, share]: [f64; 2]) -> [f64; 3] {
        let edge = part_at(&self.edge_limits, pick);
        on_edge([self.vertices[edge], self.vertices[(edge + 1) % 3]], share)
    }
}

impl Shape<3> for Triangle3D {
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 3] {
        self.inside(random.units())
    }

    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 3] {
        self.on_surface(random.units())
    }

    fn interior_points(&self, random: &mut Uniform, out: &mut [[f64; 3]]) {
        batch::fill(self, random, out, Self::inside);
    }

    fn surface_points(&self, random: &mut Uniform, out: &mut [[f64; 3]]) {
        batch::fill(self, random, out, Self::on_surface);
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

impl Region<3> for Triangle3D {
    /// Rounding moves almost every point out of the plane, so a test for "in
    /// the plane" would have no use.
    fn contains(&self, _: [f64; 3]) -> bool {
        false
    }

    fn bounds(&self) -> [[f64; 3]; 2] {
        box_around(&self.vertices)
    }

    fn interior_size(&self) -> Option<f64> {
        Some(triangle_size(self.vertices))
    }

    fn surface_size(&self) -> Option<f64> {
        Some(edges_of(self.vertices).map(edge_length).iter().sum())
    }

    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; 3], [f64; 3])> {
        let [pick, share] = random.units();
        let edge = part_at(&self.edge_limits, pick);
        let mut near = [0, 1, 2].map(|i| self.vertices[(edge + i) % 3]);
        let p = on_edge([near[0], near[1]], share);
        // Go from the edge to the third corner, at a right angle to the edge.
        scale(&mut near);
        let [from, to, third] = near;
        let along_edge = unit(minus(to, from));
        let to_third = minus(third, from);
        let slope = dot(to_third, along_edge);
        let normal = [0, 1, 2].map(|i| to_third[i] - slope * along_edge[i]);
        Some((p, unit(normal)))
    }
}
