mod lookup;
mod region;

use std::collections::HashMap;

use crate::{
    even::{self, Part},
    flat::{
        cross, dot, extent, minus, mix, pick, scale, snap, tetrahedron_point, to_limits,
        triangle_area, triangle_point, THINNEST,
    },
    hull::{convex_hull, height},
    outside::{make_directions_agree, Outside, Share},
    pieces::Pieces,
    polygon::{touches_itself, triangulate},
    repair::{cut_open_edges, edges_of, holes, join, open_edges, sorted, MeshOptions},
    shape::check_vertices,
    solid::{Filled, Rule, Solid},
    Shape, ShapeError, Uniform,
};
use lookup::Lookup;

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
///   [`MeshOptions::fill_overlaps`] has another rule.
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    vertices: Vec<[f64; 3]>,
    /// The faces, cut into triangles.
    triangles: Vec<[[f64; 3]; 3]>,
    /// Share of the surface taken by each triangle and the ones before it.
    triangle_limits: Vec<f64>,
    /// The test for the triangles that are only partly on the surface.
    hidden: Option<Box<Hidden>>,
    interior: Result<Interior, ShapeError>,
    /// Finds the triangles near a point. Only a mesh with an interior has it.
    lookup: Option<Box<Lookup>>,
}

/// Finds the points of the triangles that are inside another part.
#[derive(Debug, Clone, PartialEq)]
struct Hidden {
    outside: Outside,
    /// The number of each triangle in `outside`, if its points need a test.
    tested: Vec<Option<usize>>,
    /// The points of `outside` are divided by this number.
    power: f64,
}

impl Hidden {
    #[inline]
    fn holds(&self, triangle: usize, p: [f64; 3]) -> bool {
        self.tested[triangle]
            .is_some_and(|number| !self.outside.holds(number, p.map(|v| v / self.power)))
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Interior {
    /// Tetrahedra from one vertex of a convex mesh to all its triangles, and
    /// the share of the volume of each one and the ones before it.
    Convex([f64; 3], Vec<f64>),
    /// Boxes around any other mesh. They hold points divided by a number.
    Boxes(Box<Solid>, f64),
    /// Exact pieces of a thin mesh. They also hold points divided by a number.
    Pieces(Box<Pieces>, f64),
}

impl Interior {
    /// The triangles must be closed, and divided by `power`.
    fn of(triangles: &[[[f64; 3]; 3]], rule: Rule, power: f64) -> Result<Self, ShapeError> {
        Ok(match Filled::new(triangles, rule)? {
            Filled::Boxes(solid) => Self::Boxes(Box::new(solid), power),
            Filled::Pieces(pieces) => Self::Pieces(Box::new(pieces), power),
        })
    }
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
    ///
    /// For a damaged mesh, or for parts that overlap, see
    /// [`Mesh::with_options`].
    pub fn new(vertices: &[[f64; 3]], faces: &[impl AsRef<[usize]>]) -> Result<Self, ShapeError> {
        Self::with_options(vertices, faces, &MeshOptions::new())
    }

    /// Creates a mesh like [`Mesh::new`], with repairs or with another rule for
    /// the parts that overlap. [`MeshOptions`] explains them.
    ///
    /// ```
    /// use ubiquitous_umbrella::{Mesh, MeshOptions, Shape};
    ///
    /// // Two tetrahedra that overlap. The first one has a small crack: the
    /// // last face has its own copy of vertex 3.
    /// let vertices = [
    ///     [0.0, 0.0, 0.0],
    ///     [1.0, 0.0, 0.0],
    ///     [0.0, 1.0, 0.0],
    ///     [0.0, 0.0, 1.0],
    ///     [0.0, 0.0, 1.000001],
    ///     [0.1, 0.1, 0.1],
    ///     [1.1, 0.1, 0.1],
    ///     [0.1, 1.1, 0.1],
    ///     [0.1, 0.1, 1.1],
    /// ];
    /// let faces = [
    ///     [0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 4],
    ///     [5, 7, 6], [5, 6, 8], [6, 7, 8], [7, 5, 8],
    /// ];
    /// let options = MeshOptions::new().join_corners(1e-5).fill_overlaps();
    /// let solid = Mesh::with_options(&vertices, &faces, &options)?;
    /// solid.check_interior()?;
    /// let inside = solid.sample_interior(1000, 42);
    /// # Ok::<(), ubiquitous_umbrella::ShapeError>(())
    /// ```
    pub fn with_options(
        vertices: &[[f64; 3]],
        faces: &[impl AsRef<[usize]>],
        options: &MeshOptions,
    ) -> Result<Self, ShapeError> {
        if faces.is_empty() {
            return Err(ShapeError::NoFaces);
        }
        check_vertices(vertices)?;
        let (scaled, power) = prepare(vertices);
        let size = extent(&scaled);
        let first = first_at_same_place(&scaled);
        let rounding = 4.0 * f64::EPSILON;
        let mut tolerance = FLATNESS * size + rounding;
        let mut same = first.clone();
        let distance = match options.join_distance {
            Some(distance) => Some(check_distance(distance, distance / power, size)?),
            None => None,
        };
        if let Some(distance) = distance {
            let corners = faces.iter().flat_map(|face| face.as_ref());
            // A vertex that does not exist gives an error below.
            let mut used: Vec<_> = corners.filter_map(|i| first.get(*i).copied()).collect();
            used.sort_unstable();
            used.dedup();
            let joined = join(&scaled, &used, distance)?;
            same = first.iter().map(|i| joined[*i]).collect();
            // A corner that moved can be this far from the plane of its face.
            tolerance += distance;
        }

        let mut triangles = Vec::with_capacity(faces.len());
        let mut known = HashMap::with_capacity(faces.len());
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
            let start = triangles.len();
            cut_face(&corners, &scaled, tolerance, &mut triangles)
                .map_err(|error| error.of_face(number))?;
            if options.fills_overlaps {
                // Two parts that touch can have the same face.
                keep_direction(&corners, &mut triangles[start..]);
                continue;
            }
            corners.sort_unstable();
            // The face as it was, to know if it is the same because of a join.
            let mut before = Vec::new();
            if distance.is_some() {
                before.extend(face.iter().map(|i| first[*i]));
                before.sort_unstable();
                before.dedup();
            }
            if known
                .get(&corners)
                .is_some_and(|other: &Vec<usize>| *other != before)
            {
                return Err(ShapeError::JoinedFaces(number));
            }
            if known.insert(corners, before).is_some() {
                return Err(ShapeError::RepeatedFace(number));
            }
        }

        if let Some(distance) = distance {
            cut_open_edges(&mut triangles, &scaled, distance);
        }
        if options.closes_holes {
            for hole in holes(&triangles) {
                let start = triangles.len();
                cut_hole(&hole, &scaled, &mut triangles)
                    .ok_or(ShapeError::HoleNotClosed(sorted([hole[0], hole[1]])))?;
                keep_direction(&hole, &mut triangles[start..]);
            }
        }
        let open = open_edges(&triangles).first().copied();
        let interior = match open {
            Some(edge) => Err(ShapeError::OpenMesh(edge)),
            None => Ok(()),
        };
        if options.fills_overlaps {
            interior?;
            return Self::filled(vertices, &scaled, &mut triangles, power);
        }
        Self::from_triangles(vertices, &scaled, &triangles, |corners| {
            interior?;
            Interior::of(corners, Rule::Odd, power)
        })
        .map(Self::with_lookup)
    }

    /// Creates a closed mesh. The solid is all that any part covers.
    fn filled(
        vertices: &[[f64; 3]],
        scaled: &[[f64; 3]],
        triangles: &mut [[usize; 3]],
        power: f64,
    ) -> Result<Self, ShapeError> {
        let (parts, is_unclear) = make_directions_agree(triangles, scaled)?;
        let corners: Vec<_> = triangles.iter().map(|t| t.map(|i| scaled[i])).collect();
        let interior = Interior::of(&corners, Rule::NotZero, power);
        let outside = Outside::new(&corners);
        let shares = outside.shares(&parts, &is_unclear).map_err(|number| {
            let [edge, _, _] = edges_of(triangles[number]);
            ShapeError::UnclearDirections(sorted(edge))
        })?;
        let kept: Vec<_> = (0..triangles.len())
            .filter(|i| shares[*i] != Share::Nothing)
            .collect();
        let on_surface: Vec<_> = kept.iter().map(|i| triangles[*i]).collect();
        let mut mesh = Self::from_triangles(vertices, scaled, &on_surface, |_| interior)?;
        // The faces inside another part count too.
        let all: Vec<_> = triangles.iter().map(|t| t.map(|i| vertices[i])).collect();
        mesh.lookup = Some(Box::new(Lookup::new(&all, Rule::NotZero)));
        if shares.contains(&Share::Part) {
            let tested = kept
                .iter()
                .map(|i| (shares[*i] == Share::Part).then_some(*i));
            let hidden = Hidden {
                outside,
                tested: tested.collect(),
                power,
            };
            if !hidden
                .outside
                .has_points(|random| mesh.visible_candidate(&hidden, random).is_some())
            {
                return Err(ShapeError::NoVolume);
            }
            mesh.hidden = Some(Box::new(hidden));
        }
        Ok(mesh)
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
        .map(Self::with_lookup)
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
            hidden: None,
            interior: interior(&corners),
            lookup: None,
        })
    }

    /// Puts the triangles in an order where neighbours are close in space.
    /// Returns their numbers, and the limits for `even::pick`.
    fn along_curve(&self, limits: &[f64]) -> (Vec<usize>, Vec<f64>) {
        let center = |[a, b, c]: &[[f64; 3]; 3]| mix(*a, [*b, *c], [1.0 / 3.0; 2]);
        let centers: Vec<_> = self.triangles.iter().map(center).collect();
        even::along_curve(&centers, limits)
    }

    fn with_lookup(mut self) -> Self {
        let lookup = || Box::new(Lookup::new(&self.triangles, Rule::Odd));
        self.lookup = self.interior.is_ok().then(lookup);
        self
    }

    /// Makes a uniform point on the triangles, and keeps it if it is not
    /// inside another part. It also gives the number of its triangle.
    fn visible_candidate(
        &self,
        hidden: &Hidden,
        random: &mut Uniform,
    ) -> Option<([f64; 3], usize)> {
        let triangle = pick(&self.triangle_limits, random);
        let point = triangle_point(self.triangles[triangle], random);
        (!hidden.holds(triangle, point)).then_some((point, triangle))
    }

    /// Returns a number that is not larger than the volume, and one that is not
    /// smaller, apart from rounding. They are the same for a convex hull and for
    /// a thin mesh that was cut into pieces.
    fn volume_bounds(&self) -> Result<[f64; 2], ShapeError> {
        let (bounds, power) = match &self.interior {
            Ok(Interior::Convex(top, _)) => {
                let mut corners = self.triangles.as_flattened().to_vec();
                corners.push(*top);
                let power = scale(&mut corners);
                let top = corners[corners.len() - 1];
                let (triangles, _) = corners.as_chunks::<3>();
                let six_volumes = triangles.iter().map(|t| height(*t, top).abs());
                ([six_volumes.sum::<f64>() / 6.0; 2], power)
            }
            Ok(Interior::Boxes(solid, power)) => (solid.volume_bounds(), *power),
            Ok(Interior::Pieces(pieces, power)) => ([pieces.volume(); 2], *power),
            Err(error) => return Err(*error),
        };
        Ok(bounds.map(|volume| volume * power * power * power))
    }

    /// The vertices, in the order that was given. For a convex hull, only
    /// those on the hull.
    pub fn vertices(&self) -> &[[f64; 3]] {
        &self.vertices
    }

    /// The faces, cut into triangles. With [`MeshOptions::fill_overlaps`], the
    /// triangles that are fully inside another part are not here.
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
                    None => try_again(random.detour(), |random| solid.candidate(random)),
                };
                point.map(|v| v * power)
            }
            Ok(Interior::Pieces(pieces, power)) => pieces.point(random).map(|v| v * power),
            Err(error) => panic!("{error}"),
        }
    }

    /// Large triangles must get more points than small triangles.
    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; 3] {
        if let Some(hidden) = &self.hidden {
            let candidate = |random: &mut Uniform| Some(self.visible_candidate(hidden, random)?.0);
            return match candidate(random) {
                Some(point) => point,
                None => try_again(random.detour(), candidate),
            };
        }
        triangle_point(self.triangles[pick(&self.triangle_limits, random)], random)
    }

    fn fill_interior_even(&self, out: &mut [[f64; 3]], seed: u64) {
        match &self.interior {
            Ok(Interior::Convex(top, limits)) => {
                let (order, limits) = self.along_curve(limits);
                even::fill(out, seed, Part::Interior, |[u, v, w]| {
                    let (part, rest) = even::pick(&limits, u);
                    let [a, b, c] = self.triangles[order[part]];
                    even::tetrahedron_point([*top, a, b, c], [v, w, rest])
                });
            }
            Ok(Interior::Boxes(solid, power)) => {
                let candidate = solid.even_candidates();
                even::fill_some(out, seed, Part::Interior, |unit| {
                    candidate(unit).map(|p| p.map(|v| v * power))
                });
            }
            Ok(Interior::Pieces(pieces, power)) => {
                let point = pieces.even_point();
                even::fill(out, seed, Part::Interior, |unit| {
                    point(unit).map(|v| v * power)
                });
            }
            Err(error) => panic!("{error}"),
        }
    }

    fn fill_surface_even(&self, out: &mut [[f64; 3]], seed: u64) {
        let (order, limits) = self.along_curve(&self.triangle_limits);
        let place = |[u, v, _]: [f64; 3]| {
            let (part, rest) = even::pick(&limits, u);
            let point = even::triangle_point(self.triangles[order[part]], [rest, v]);
            (order[part], point)
        };
        match &self.hidden {
            Some(hidden) => even::fill_some(out, seed, Part::Surface, |unit| {
                let (triangle, point) = place(unit);
                (!hidden.holds(triangle, point)).then_some(point)
            }),
            None => even::fill(out, seed, Part::Surface, |unit| place(unit).1),
        }
    }
}

/// Goes on for a point whose first candidate was refused.
#[cold]
fn try_again(
    mut random: Uniform,
    candidate: impl Fn(&mut Uniform) -> Option<[f64; 3]>,
) -> [f64; 3] {
    loop {
        if let Some(point) = candidate(&mut random) {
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

/// Returns the distance in a mesh that was divided by a number.
fn check_distance(distance: f64, divided: f64, size: f64) -> Result<f64, ShapeError> {
    if distance.is_finite() && distance > 0.0 && divided < size {
        Ok(divided)
    } else {
        Err(ShapeError::InvalidJoinDistance)
    }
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
    let start = vertices[face[0]];
    let from_start: Vec<_> = face.iter().map(|i| minus(vertices[*i], start)).collect();
    let normal = mean_direction(&from_start);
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
    cut_outline(face, &outline, triangles).ok_or(BadFace::SelfIntersecting)
}

/// Returns a direction at a right angle to a face. Its length is twice the
/// area. The corners are seen from the first one.
fn mean_direction(from_start: &[[f64; 3]]) -> [f64; 3] {
    from_start.windows(2).fold([0.0; 3], |sum, pair| {
        let product = cross(pair[0], pair[1]);
        [0, 1, 2].map(|i| sum[i] + product[i])
    })
}

/// Cuts a face into triangles, from its corners in a flat view. Returns nothing
/// when the outline crosses or touches itself there.
fn cut_outline(
    face: &[usize],
    outline: &[[f64; 2]],
    triangles: &mut Vec<[usize; 3]>,
) -> Option<()> {
    if touches_itself(outline) {
        return None;
    }
    let cut = triangulate(outline)?;
    triangles.extend(cut.iter().map(|t| t.map(|i| face[i])));
    Some(())
}

/// Cuts a hole into triangles. It does not have to be flat, so look at it from
/// its front, and not along an axis.
fn cut_hole(hole: &[usize], vertices: &[[f64; 3]], triangles: &mut Vec<[usize; 3]>) -> Option<()> {
    if let [a, b, c] = *hole {
        triangles.push([a, b, c]);
        return Some(());
    }
    let start = vertices[hole[0]];
    let from_start: Vec<_> = hole.iter().map(|i| minus(vertices[*i], start)).collect();
    let normal = mean_direction(&from_start);
    let smallest = |i: &usize, j: &usize| normal[*i].abs().total_cmp(&normal[*j].abs());
    let mut axis = [0.0; 3];
    axis[(0..3).min_by(smallest).unwrap_or(0)] = 1.0;
    let across = cross(axis, normal);
    let up = cross(normal, across);
    let view = [across, up].map(|side| {
        let length = dot(side, side).sqrt();
        side.map(|v| v / length)
    });
    if !view.as_flattened().iter().all(|v| v.is_finite()) {
        return None;
    }
    let outline: Vec<_> = from_start
        .iter()
        .map(|p| view.map(|side| snap(dot(side, *p))))
        .collect();
    cut_outline(hole, &outline, triangles)
}

/// Gives the direction of a face to the triangles that it was cut into.
fn keep_direction(face: &[usize], triangles: &mut [[usize; 3]]) {
    let backwards = [face[1], face[0]];
    if triangles.iter().any(|t| edges_of(*t).contains(&backwards)) {
        for triangle in triangles {
            triangle.swap(1, 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_volume_is_between_its_bounds() {
        let tetrahedron = |low: f64, size: f64| {
            let far = low + size;
            [[low; 3], [far, low, low], [low, far, low], [low, low, far]]
        };
        let faces = [[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]];
        let points = tetrahedron(5.0, 6.0);
        let is_close = |value: f64, expected: f64| (value / expected - 1.0).abs() < 1e-9;

        let [low, high] = Mesh::convex_hull(&points).unwrap().volume_bounds().unwrap();
        assert!(low == high && is_close(low, 36.0));
        let [low, high] = Mesh::new(&points, &faces).unwrap().volume_bounds().unwrap();
        assert!(30.0 < low && low < 36.0 && 36.0 < high && high < 42.0);

        // A thin wall, between two tetrahedra with the same corner angles.
        let inner = tetrahedron(5.0 + 1e-6, 6.0 - 1e-5);
        let points = [points, inner].concat();
        let hollow = [faces, faces.map(|f| f.map(|i| i + 4))].concat();
        let mesh = Mesh::new(&points, &hollow).unwrap();
        let [low, high] = mesh.volume_bounds().unwrap();
        // The difference of two cubes, without the loss of digits.
        let expected = (3.0 * 36.0 * 1e-5 - 3.0 * 6.0 * 1e-10 + 1e-15) / 6.0;
        assert!(low == high && is_close(low, expected), "{low} {expected}");

        let open = Mesh::new(&points, &faces[..3]).unwrap();
        assert!(open.volume_bounds().is_err());
    }
}
