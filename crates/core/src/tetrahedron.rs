use robust::{orient3d, Coord3D};

use crate::{
    flat::{extent, mix, pick, scale, to_limits, triangle_area, triangle_point, THINNEST},
    shape::check_vertices,
    Shape, ShapeError, Uniform,
};

/// The vertices of each face.
const FACES: [[usize; 3]; 4] = [[1, 2, 3], [0, 2, 3], [0, 1, 3], [0, 1, 2]];

/// A tetrahedron in 3D, given by its 4 vertices. Its surface is its 4 faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tetrahedron {
    vertices: [[f64; 3]; 4],
    /// Share of the surface taken by each face and the faces before it.
    face_limits: [f64; 4],
}

impl Tetrahedron {
    /// Creates a tetrahedron. The vertices must be finite and not in one
    /// plane.
    pub fn new(vertices: [[f64; 3]; 4]) -> Result<Self, ShapeError> {
        check_vertices(&vertices)?;
        let mut scaled = vertices;
        scale(&mut scaled);
        let areas = FACES.map(|face| triangle_area(face.map(|i| scaled[i])));
        let largest = areas.iter().fold(0.0f64, |max, a| max.max(*a));
        // The volume is height * area / 3, and `orient3d` gives 6 volumes.
        // A plain formula has too much rounding error for long, thin shapes.
        let [a, b, c, d] = scaled.map(|[x, y, z]| Coord3D { x, y, z });
        let height_times_area = orient3d(a, b, c, d).abs() / 2.0;
        let size = extent(&scaled);
        // Without an area, all the vertices are on one line.
        if largest <= THINNEST * size * size || height_times_area <= THINNEST * size * largest {
            return Err(ShapeError::FlatTetrahedron);
        }
        let mut face_limits = areas;
        to_limits(&mut face_limits);
        Ok(Self {
            vertices,
            face_limits,
        })
    }

    /// The vertices, in the order that was given.
    pub fn vertices(&self) -> [[f64; 3]; 4] {
        self.vertices
    }

    /// For the GPU crate, which must pick the same face as this crate.
    #[doc(hidden)]
    pub fn face_limits(&self) -> [f64; 4] {
        self.face_limits
    }
}

impl Shape<3> for Tetrahedron {
    /// Three uniform cuts split a line of length 1 into 4 gaps. The gaps are
    /// uniform among all sets of 4 shares with a sum of 1. So they are the
    /// shares of the 4 vertices.
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 3] {
        let (x, y, z) = (random.unit(), random.unit(), random.unit());
        let low = x.min(y).min(z);
        let middle = x.min(y).max(x.max(y).min(z));
        let high = x.max(y).max(z);
        let [a, b, c, d] = self.vertices;
        mix(a, [b, c, d], [low, middle - low, high - middle])
    }

    /// Large faces must get more points than small faces.
    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 3] {
        let face = FACES[pick(&self.face_limits, random)];
        triangle_point(face.map(|i| self.vertices[i]), random)
    }
}
