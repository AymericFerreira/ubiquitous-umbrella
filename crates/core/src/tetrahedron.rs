use robust::{orient3d, Coord3D};

use crate::{
    batch,
    even::{self, Part},
    flat::{
        extent, in_tetrahedron, in_triangle, part_at, scale, snap, to_limits, triangle_area,
        THINNEST,
    },
    hull::height,
    region::{box_around, is_in_box, triangle_normal, triangle_size},
    shape::check_vertices,
    Region, Shape, ShapeError, Uniform,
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

    #[inline(always)]
    fn inside(&self, numbers: [f64; 3]) -> [f64; 3] {
        in_tetrahedron(self.vertices, numbers)
    }

    /// Large faces must get more points than small faces.
    #[inline(always)]
    fn on_surface(&self, [pick, s, t]: [f64; 3]) -> [f64; 3] {
        let face = FACES[part_at(&self.face_limits, pick)];
        in_triangle(face.map(|i| self.vertices[i]), [s, t])
    }
}

impl Shape<3> for Tetrahedron {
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
        even::fill(out, seed, Part::Interior, |unit| {
            even::tetrahedron_point(self.vertices, unit)
        });
    }

    fn fill_surface_even(&self, out: &mut [[f64; 3]], seed: u64) {
        even::fill(out, seed, Part::Surface, |[u, v, _]| {
            let (face, rest) = even::pick(&self.face_limits, u);
            even::triangle_point(FACES[face].map(|i| self.vertices[i]), [rest, v])
        });
    }
}

impl Region<3> for Tetrahedron {
    /// The point replaces one vertex after the other. When it is inside, the
    /// new tetrahedron always turns in the same direction as the old one.
    fn contains(&self, p: [f64; 3]) -> bool {
        // Then the point does not change the scale much.
        if !is_in_box(self.bounds(), p) {
            return false;
        }
        let [a, b, c, d] = self.vertices;
        let mut near = [a, b, c, d, p];
        scale(&mut near);
        let [a, b, c, d, p] = near.map(|v| v.map(snap));
        let is_positive = height([a, b, c], d) > 0.0;
        [
            ([p, b, c], d),
            ([a, p, c], d),
            ([a, b, p], d),
            ([a, b, c], p),
        ]
        .into_iter()
        .all(|(triangle, top)| {
            let volume = height(triangle, top);
            volume == 0.0 || (volume > 0.0) == is_positive
        })
    }

    fn bounds(&self) -> [[f64; 3]; 2] {
        box_around(&self.vertices)
    }

    fn interior_size(&self) -> Option<f64> {
        let mut scaled = self.vertices;
        let power = scale(&mut scaled);
        let [a, b, c, d] = scaled;
        Some(height([a, b, c], d).abs() / 6.0 * power * power * power)
    }

    fn surface_size(&self) -> Option<f64> {
        let faces = FACES.map(|face| face.map(|i| self.vertices[i]));
        Some(faces.map(triangle_size).iter().sum())
    }

    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; 3], [f64; 3])> {
        let [pick, s, t] = random.units();
        let face = FACES[part_at(&self.face_limits, pick)].map(|i| self.vertices[i]);
        Some((in_triangle(face, [s, t]), triangle_normal(face)))
    }
}
