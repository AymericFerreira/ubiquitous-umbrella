use std::collections::{HashMap, HashSet};

use crate::{
    even::{self, Part},
    flat::{
        cross, dot, extent, minus, mix, pick, scale, snap, tetrahedron_point, to_limits,
        triangle_area, triangle_point, THINNEST,
    },
    hull::{convex_hull, height},
    polygon::{touches_itself, triangulate},
    shape::check_vertices,
    solid::Solid,
    Shape, ShapeError, Uniform,
};

/// The corners of a face can be this far from its plane, as a share of the
/// size of the mesh. Files often keep only 6 or 7 digits, so the corners of a
/// flat face are rarely exactly in one plane.
const FLATNESS: f64 = 1e-6;

/// A shape in 3D made of flat faces, given by its vertices and its faces.
///
/// The surface is the faces. A mesh can be open, or even one single face.
///
/// The interior exists only when the mesh is **closed**: each edge belongs to
/// an even number of faces, and most often to 2. If it is open,
/// [`Shape::check_interior`] gives the reason, and asking for interior points
/// panics.
///
/// A point is inside when a line from it to far away crosses the faces an odd
/// number of times. So:
///
/// - the direction of the faces does not matter,
/// - a closed surface inside another one makes a cavity,
/// - several separate parts are fine,
/// - where two parts overlap, or where the mesh crosses itself, the common
///   space is crossed twice, so it is **outside**. This is not checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    vertices: Vec<[f64; 3]>,
    /// The faces, cut into triangles.
    triangles: Vec<[[f64; 3]; 3]>,
    /// Share of the surface taken by each triangle and the ones before it.
    triangle_limits: Vec<f64>,
    interior: Result<Interior, ShapeError>,
}

#[derive(Debug, Clone, PartialEq)]
enum Interior {
    /// Tetrahedra from one vertex of a convex mesh to all its triangles, and
    /// the share of the volume of each one and the ones before it.
    Convex([f64; 3], Vec<f64>),
    /// Boxes around any other mesh. They hold points divided by a number.
    Boxes(Solid, f64),
}

impl Mesh {
    /// Creates a mesh. Each face is a list of 3 or more vertex numbers,
    /// counted from 0, in order around the face.
    ///
    /// - Vertices at exactly the same place count as one vertex. STL files
    ///   repeat all of them.
    /// - A face with more than 3 vertices can be convex or not. It must be
    ///   flat: its vertices can be away from its plane by one millionth of the
    ///   size of the mesh. Its outline must not cross or touch itself.
    /// - A triangle with no area is fine. It gets no points.
    /// - Two faces cannot have the same vertices. But faces that overlap in
    ///   another way are not found, and get points twice.
    ///
    /// ```
    /// use ubiquitous_umbrella::{Mesh, Shape};
    ///
    /// // A pyramid with a square base.
    /// let vertices = [
    ///     [0.0, 0.0, 0.0],
    ///     [2.0, 0.0, 0.0],
    ///     [2.0, 2.0, 0.0],
    ///     [0.0, 2.0, 0.0],
    ///     [1.0, 1.0, 3.0],
    /// ];
    /// let faces = [vec![0, 1, 2, 3], vec![0, 1, 4], vec![1, 2, 4], vec![2, 3, 4], vec![3, 0, 4]];
    /// let pyramid = Mesh::new(&vertices, &faces)?;
    /// pyramid.check_interior()?;
    /// let inside = pyramid.sample_interior(1000, 42);
    /// # Ok::<(), ubiquitous_umbrella::ShapeError>(())
    /// ```
    ///
    /// All the slow work is done here, and not for each point. The time
    /// mostly grows with the number of faces.
    pub fn new(vertices: &[[f64; 3]], faces: &[impl AsRef<[usize]>]) -> Result<Self, ShapeError> {
        if faces.is_empty() {
            return Err(ShapeError::NoFaces);
        }
        check_vertices(vertices)?;
        let (scaled, power) = prepare(vertices);
        let same = first_at_same_place(&scaled);
        let rounding = 4.0 * f64::EPSILON;
        let tolerance = FLATNESS * extent(&scaled) + rounding;

        let mut triangles = Vec::with_capacity(faces.len());
        let mut edges = Vec::with_capacity(3 * faces.len());
        let mut known = HashSet::with_capacity(faces.len());
        for (number, face) in faces.iter().enumerate() {
            let face = face.as_ref();
            if face.len() < 3 {
                return Err(ShapeError::TooFewFaceVertices(number));
            }
            if face.iter().any(|i| *i >= vertices.len()) {
                return Err(ShapeError::UnknownVertex(number));
            }
            let mut corners: Vec<_> = face.iter().map(|i| same[*i]).collect();
            // A vertex twice in a row counts once.
            corners.dedup();
            while corners.len() > 1 && corners.first() == corners.last() {
                corners.pop();
            }
            if corners.len() < 3 {
                continue;
            }
            cut_face(&corners, &scaled, tolerance, &mut triangles)
                .map_err(|error| error.of_face(number))?;
            let next = corners.iter().cycle().skip(1);
            edges.extend(
                corners
                    .iter()
                    .zip(next)
                    .map(|(p, q)| [*p.min(q), *p.max(q)]),
            );
            corners.sort_unstable();
            if !known.insert(corners) {
                return Err(ShapeError::RepeatedFace(number));
            }
        }

        let interior = match open_edge(edges) {
            Some(edge) => Err(ShapeError::OpenMesh(edge)),
            None => Ok(()),
        };
        Self::from_triangles(vertices, &scaled, &triangles, |corners| {
            interior?;
            Ok(Interior::Boxes(Solid::new(corners)?, power))
        })
    }

    /// Creates the convex hull of points: the smallest convex solid that holds
    /// them all. It is like a rubber sheet pulled tight around the points.
    ///
    /// The order of the points does not change the solid. But it can change the
    /// points that a seed gives. Points inside the hull are **ignored**, and so
    /// are repeated points. So this is only right for a
    /// solid without inward corners, holes or cavities. For the others, the
    /// corners do not tell where the faces are: use [`Mesh::new`].
    ///
    /// It needs at least 4 points that are not in one plane. Sampling the
    /// interior needs no test and no second try, so it is faster than with
    /// [`Mesh::new`].
    pub fn convex_hull(points: &[[f64; 3]]) -> Result<Self, ShapeError> {
        check_vertices(points)?;
        let (scaled, _) = prepare(points);
        let triangles = convex_hull(&scaled).ok_or(ShapeError::FlatHull)?;

        // Keep only the points on the hull, in the order that was given.
        let mut used: Vec<_> = triangles.iter().flatten().copied().collect();
        used.sort_unstable();
        used.dedup();
        let new_number = |old: usize| used.partition_point(|i| *i < old);
        let triangles: Vec<_> = triangles.iter().map(|t| t.map(new_number)).collect();
        let vertices: Vec<_> = used.iter().map(|i| points[*i]).collect();
        let scaled: Vec<_> = used.iter().map(|i| scaled[*i]).collect();
        Self::from_triangles(&vertices, &scaled, &triangles, |corners| {
            // All the triangles can be seen from the first vertex, because the
            // solid is convex. Those around it give no volume.
            let mut limits: Vec<_> = corners
                .iter()
                .map(|t| height(*t, scaled[0]).abs())
                .collect();
            to_limits(&mut limits);
            Ok(Interior::Convex(vertices[0], limits))
        })
    }

    fn from_triangles(
        vertices: &[[f64; 3]],
        scaled: &[[f64; 3]],
        triangles: &[[usize; 3]],
        interior: impl FnOnce(&[[[f64; 3]; 3]]) -> Result<Interior, ShapeError>,
    ) -> Result<Self, ShapeError> {
        let corners: Vec<_> = triangles.iter().map(|t| t.map(|i| scaled[i])).collect();
        let mut triangle_limits: Vec<_> = corners.iter().map(|t| real_area(*t)).collect();
        if triangle_limits.iter().sum::<f64>() <= 0.0 {
            return Err(ShapeError::FlatMesh);
        }
        to_limits(&mut triangle_limits);
        Ok(Self {
            vertices: vertices.to_vec(),
            triangles: triangles.iter().map(|t| t.map(|i| vertices[i])).collect(),
            triangle_limits,
            interior: interior(&corners),
        })
    }

    /// Puts the triangles in an order where neighbours are close in space.
    /// `limits` are the shares of the triangles in the usual order.
    fn along_curve(&self, limits: &[f64]) -> (Vec<[[f64; 3]; 3]>, Vec<f64>) {
        let center = |[a, b, c]: &[[f64; 3]; 3]| mix(*a, [*b, *c], [1.0 / 3.0; 2]);
        let centers: Vec<_> = self.triangles.iter().map(center).collect();
        let (order, limits) = even::along_curve(&centers, limits);
        let triangles = order.iter().map(|i| self.triangles[*i]).collect();
        (triangles, limits)
    }

    /// The vertices, in the order that was given. For a convex hull, only
    /// those on the hull.
    pub fn vertices(&self) -> &[[f64; 3]] {
        &self.vertices
    }

    /// The faces, cut into triangles.
    pub fn triangles(&self) -> &[[[f64; 3]; 3]] {
        &self.triangles
    }
}

impl Shape<3> for Mesh {
    fn check_interior(&self) -> Result<(), ShapeError> {
        self.interior.as_ref().map(|_| ()).map_err(|error| *error)
    }

    /// Most points need one candidate. The others go on far away in the
    /// random stream, like for the surface of an `Ellipsoid`.
    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; 3] {
        match &self.interior {
            Ok(Interior::Convex(top, limits)) => {
                let [a, b, c] = self.triangles[pick(limits, random)];
                tetrahedron_point([*top, a, b, c], random)
            }
            Ok(Interior::Boxes(solid, power)) => {
                let point = match solid.candidate(random) {
                    Some(point) => point,
                    None => try_again(solid, random.detour()),
                };
                point.map(|v| v * power)
            }
            Err(error) => panic!("{error}"),
        }
    }

    /// Large triangles must get more points than small triangles.
    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 3] {
        triangle_point(self.triangles[pick(&self.triangle_limits, random)], random)
    }

    fn fill_interior_even(&self, out: &mut [[f64; 3]], seed: u64) {
        match &self.interior {
            Ok(Interior::Convex(top, limits)) => {
                let (triangles, limits) = self.along_curve(limits);
                even::fill(out, seed, Part::Interior, |[u, v, w]| {
                    let (part, rest) = even::pick(&limits, u);
                    let [a, b, c] = triangles[part];
                    even::tetrahedron_point([*top, a, b, c], [v, w, rest])
                });
            }
            Ok(Interior::Boxes(solid, power)) => {
                let candidate = solid.even_candidates();
                even::fill_some(out, seed, Part::Interior, |unit| {
                    candidate(unit).map(|p| p.map(|v| v * power))
                });
            }
            Err(error) => panic!("{error}"),
        }
    }

    fn fill_surface_even(&self, out: &mut [[f64; 3]], seed: u64) {
        let (triangles, limits) = self.along_curve(&self.triangle_limits);
        even::fill(out, seed, Part::Surface, |[u, v, _]| {
            let (part, rest) = even::pick(&limits, u);
            even::triangle_point(triangles[part], [rest, v])
        });
    }
}

/// Goes on for a point whose first candidate was refused.
#[cold]
fn try_again(solid: &Solid, mut random: Uniform) -> [f64; 3] {
    loop {
        if let Some(point) = solid.candidate(&mut random) {
            return point;
        }
    }
}

/// Returns the area of a triangle, or 0 when its corners are on one line.
/// Rounding can give a tiny area to such a triangle.
fn real_area(triangle: [[f64; 3]; 3]) -> f64 {
    let area = triangle_area(triangle);
    let size = extent(&triangle);
    if area <= THINNEST * size * size {
        0.0
    } else {
        area
    }
}

/// Brings the vertices between -2 and 2, for the exact tests. Returns the
/// number that divides them.
fn prepare(vertices: &[[f64; 3]]) -> (Vec<[f64; 3]>, f64) {
    let mut scaled = vertices.to_vec();
    let power = scale(&mut scaled);
    for v in scaled.iter_mut().flatten() {
        *v = snap(*v);
    }
    (scaled, power)
}

/// Returns, for each vertex, the number of the first one at the same place.
fn first_at_same_place(vertices: &[[f64; 3]]) -> Vec<usize> {
    let mut first = HashMap::with_capacity(vertices.len());
    vertices
        .iter()
        .enumerate()
        .map(|(i, v)| *first.entry(v.map(f64::to_bits)).or_insert(i))
        .collect()
}

/// Returns the first edge that belongs to an odd number of faces.
fn open_edge(mut edges: Vec<[usize; 2]>) -> Option<[usize; 2]> {
    edges.sort_unstable();
    let mut groups = edges.chunk_by(|p, q| p == q);
    groups
        .find(|group| !group.len().is_multiple_of(2))
        .map(|group| group[0])
}

enum BadFace {
    NotFlat,
    SelfIntersecting,
}

impl BadFace {
    fn of_face(self, number: usize) -> ShapeError {
        match self {
            Self::NotFlat => ShapeError::FaceNotFlat(number),
            Self::SelfIntersecting => ShapeError::SelfIntersectingFace(number),
        }
    }
}

/// Cuts a face into triangles, and adds them to the list.
fn cut_face(
    face: &[usize],
    vertices: &[[f64; 3]],
    tolerance: f64,
    triangles: &mut Vec<[usize; 3]>,
) -> Result<(), BadFace> {
    if let [a, b, c] = *face {
        triangles.push([a, b, c]);
        return Ok(());
    }
    // The sum of these products is at a right angle to the face. Its length is
    // twice the area.
    let start = vertices[face[0]];
    let from_start: Vec<_> = face.iter().map(|i| minus(vertices[*i], start)).collect();
    let normal = from_start.windows(2).fold([0.0; 3], |sum, pair| {
        let product = cross(pair[0], pair[1]);
        [0, 1, 2].map(|i| sum[i] + product[i])
    });
    let length = dot(normal, normal).sqrt();
    let heights = || from_start.iter().map(|v| dot(*v, normal));
    let highest = heights().fold(f64::NEG_INFINITY, f64::max);
    let lowest = heights().fold(f64::INFINITY, f64::min);
    if highest - lowest > 2.0 * tolerance * length {
        return Err(BadFace::NotFlat);
    }
    // Look at the face along the axis that shows it best. The other two
    // coordinates do not change, so points on one line stay on one line.
    let largest = |i: &usize, j: &usize| normal[*i].abs().total_cmp(&normal[*j].abs());
    let axis = (0..3).max_by(largest).unwrap_or(2);
    let outline: Vec<_> = face
        .iter()
        .map(|i| [(axis + 1) % 3, (axis + 2) % 3].map(|k| vertices[*i][k]))
        .collect();
    if touches_itself(&outline) {
        return Err(BadFace::SelfIntersecting);
    }
    let cut = triangulate(&outline).ok_or(BadFace::SelfIntersecting)?;
    triangles.extend(cut.iter().map(|t| t.map(|i| face[i])));
    Ok(())
}
