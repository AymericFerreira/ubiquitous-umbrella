use std::fmt;

use rayon::prelude::*;

use crate::Uniform;

/// Points per block. Each block has its own random stream, so the number of
/// threads never changes the result. Changing this value changes the points
/// that a seed gives. Up to this many points, no other thread is used.
pub const BLOCK: usize = 16_384;

/// Keeps surface streams apart from interior streams. Without it, the same
/// seed would give related points inside and on the surface.
const SURFACE_STREAMS: u64 = 1 << 63;

/// A shape in `D` dimensions that can give uniform random points.
///
/// When a direct formula exists, a point function should always use the same
/// number of random numbers. Then the numbers of point `i` are at a known
/// place, and a GPU can compute each point alone.
pub trait Shape<const D: usize>: Sync {
    /// Tells if the shape has an interior.
    ///
    /// Only a [`Mesh`](crate::Mesh) can have none, for example when it is
    /// open. Then the error gives the reason, and asking for interior points
    /// panics. All the other shapes always have an interior.
    fn check_interior(&self) -> Result<(), ShapeError> {
        Ok(())
    }

    /// Returns one uniform point inside the shape.
    ///
    /// # Panics
    ///
    /// Panics if [`Shape::check_interior`] gives an error.
    fn interior_point(&self, random: &mut Uniform) -> [f64; D];

    /// Returns one uniform point on the boundary of the shape.
    /// In 2D, the boundary is the outline.
    fn surface_point(&self, random: &mut Uniform) -> [f64; D];

    /// Fills `out` with the next points of [`Shape::interior_point`]. A shape
    /// can do this faster than one by one, but the bits must be the same.
    #[doc(hidden)]
    fn interior_points(&self, random: &mut Uniform, out: &mut [[f64; D]]) {
        for p in out {
            *p = self.interior_point(random);
        }
    }

    /// Fills `out` with the next points of [`Shape::surface_point`], like
    /// [`Shape::interior_points`].
    #[doc(hidden)]
    fn surface_points(&self, random: &mut Uniform, out: &mut [[f64; D]]) {
        for p in out {
            *p = self.surface_point(random);
        }
    }

    /// Fills `out` with uniform points inside the shape.
    fn fill_interior(&self, out: &mut [[f64; D]], seed: u64) {
        fill(out, seed, 0, |random, out| {
            self.interior_points(random, out);
        });
    }

    /// Fills `out` with uniform points on the boundary of the shape.
    fn fill_surface(&self, out: &mut [[f64; D]], seed: u64) {
        fill(out, seed, SURFACE_STREAMS, |random, out| {
            self.surface_points(random, out);
        });
    }

    /// Fills `out` with points that are spread more evenly than random points.
    ///
    /// Each point alone is uniform, but the points are not independent: they
    /// avoid groups and gaps. The mean of a smooth function over them is much
    /// closer to the exact one. Use a power of 2 for the number of points, or
    /// at least a large multiple of one.
    ///
    /// Other seeds give independent sets. So the spread of the means of some
    /// seeds tells how large the error is.
    ///
    /// A shape without a way to spread its points gives random points. In this
    /// crate, this is the case for the surface of a
    /// [`Combined`](crate::Combined) shape and of a
    /// [`Formula`](crate::Formula), and for the interior of the few that fill
    /// almost nothing of the box around them.
    ///
    /// # Panics
    ///
    /// Panics if [`Shape::check_interior`] gives an error.
    fn fill_interior_even(&self, out: &mut [[f64; D]], seed: u64) {
        self.fill_interior(out, seed);
    }

    /// Like [`Shape::fill_interior_even`], on the boundary of the shape.
    fn fill_surface_even(&self, out: &mut [[f64; D]], seed: u64) {
        self.fill_surface(out, seed);
    }

    /// Same points as [`Shape::fill_interior`], stored column by column: first
    /// all the x, then all the y, and so on. R and MATLAB store tables this way.
    ///
    /// # Panics
    ///
    /// Panics if the length of `out` is not a multiple of `D`.
    fn fill_interior_columns(&self, out: &mut [f64], seed: u64) {
        fill_columns(out, seed, 0, |random, out| {
            self.interior_points(random, out);
        });
    }

    /// Same points as [`Shape::fill_surface`], stored column by column.
    ///
    /// # Panics
    ///
    /// Panics if the length of `out` is not a multiple of `D`.
    fn fill_surface_columns(&self, out: &mut [f64], seed: u64) {
        fill_columns(out, seed, SURFACE_STREAMS, |random, out| {
            self.surface_points(random, out);
        });
    }

    /// Returns `n` uniform points inside the shape.
    fn sample_interior(&self, n: usize, seed: u64) -> Vec<[f64; D]> {
        let mut out = vec![[0.0; D]; n];
        self.fill_interior(&mut out, seed);
        out
    }

    /// Returns `n` uniform points on the boundary of the shape.
    fn sample_surface(&self, n: usize, seed: u64) -> Vec<[f64; D]> {
        let mut out = vec![[0.0; D]; n];
        self.fill_surface(&mut out, seed);
        out
    }

    /// Returns `n` even points inside the shape. See
    /// [`Shape::fill_interior_even`].
    fn sample_interior_even(&self, n: usize, seed: u64) -> Vec<[f64; D]> {
        let mut out = vec![[0.0; D]; n];
        self.fill_interior_even(&mut out, seed);
        out
    }

    /// Returns `n` even points on the boundary of the shape.
    fn sample_surface_even(&self, n: usize, seed: u64) -> Vec<[f64; D]> {
        let mut out = vec![[0.0; D]; n];
        self.fill_surface_even(&mut out, seed);
        out
    }
}

fn fill<const D: usize>(
    out: &mut [[f64; D]],
    seed: u64,
    first_stream: u64,
    points: impl Fn(&mut Uniform, &mut [[f64; D]]) + Sync,
) {
    let fill_block = |(index, block): (usize, &mut [[f64; D]])| {
        let mut random = Uniform::new(seed, first_stream + index as u64);
        points(&mut random, block);
    };
    if out.len() <= BLOCK {
        // One block: waking up other threads would only cost time.
        fill_block((0, out));
    } else {
        out.par_chunks_mut(BLOCK).enumerate().for_each(fill_block);
    }
}

fn fill_columns<const D: usize>(
    out: &mut [f64],
    seed: u64,
    first_stream: u64,
    points: impl Fn(&mut Uniform, &mut [[f64; D]]) + Sync,
) {
    assert!(
        out.len().is_multiple_of(D),
        "the length must be a multiple of {D}"
    );
    let n = out.len() / D;
    if n == 0 {
        return;
    }
    // Block i has one part in each column.
    let mut columns = out.chunks_mut(n).map(|column| column.chunks_mut(BLOCK));
    let mut columns: [_; D] = std::array::from_fn(|_| columns.next().unwrap());
    let mut blocks: Vec<[&mut [f64]; D]> = (0..n.div_ceil(BLOCK))
        .map(|_| std::array::from_fn(|axis| columns[axis].next().unwrap()))
        .collect();
    let fill_block = |(index, block): (usize, &mut [&mut [f64]; D])| {
        let mut random = Uniform::new(seed, first_stream + index as u64);
        // Points are made in rows. A short table of them stays in the fastest
        // memory.
        let mut rows = [[0.0; D]; 64];
        let count = block[0].len();
        for start in (0..count).step_by(rows.len()) {
            let end = count.min(start + rows.len());
            let rows = &mut rows[..end - start];
            points(&mut random, rows);
            for (axis, column) in block.iter_mut().enumerate() {
                for (value, p) in column[start..end].iter_mut().zip(&*rows) {
                    *value = p[axis];
                }
            }
        }
    };
    if blocks.len() == 1 {
        fill_block((0, &mut blocks[0]));
    } else {
        blocks.par_iter_mut().enumerate().for_each(fill_block);
    }
}

/// The reason why a shape could not be created.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ShapeError {
    /// The radius is zero, negative, infinite or not a number.
    InvalidRadius,
    /// A radius is zero, negative, infinite or not a number.
    InvalidRadii,
    /// The minor radius of a torus is larger than its major radius.
    MinorRadiusTooLarge,
    /// The height is zero, negative, infinite or not a number.
    InvalidHeight,
    /// A size is zero, negative, infinite or not a number.
    InvalidSize,
    /// A coordinate of the center is infinite or not a number.
    InvalidCenter,
    /// The center is too far from 0 for the size of the shape. Only a few
    /// places are left there for its points.
    TooFarFromZero,
    /// A coordinate of a vertex is infinite or not a number.
    InvalidVertex,
    /// The 3 vertices of a triangle are on one line.
    FlatTriangle,
    /// The 4 vertices of a tetrahedron are in one plane.
    FlatTetrahedron,
    /// A polygon has fewer than 3 vertices.
    TooFewVertices,
    /// The area of a polygon is zero: its vertices are on one line.
    FlatPolygon,
    /// The outline of a polygon crosses or touches itself, or repeats a
    /// vertex.
    SelfIntersectingPolygon,
    /// A hole of a polygon is not inside the outline.
    HoleOutside,
    /// Two holes of a polygon touch or overlap, or a hole touches the outline.
    TouchingHoles,
    /// A mesh has no faces.
    NoFaces,
    /// This face of a mesh has fewer than 3 vertices. Faces are counted
    /// from 0.
    TooFewFaceVertices(usize),
    /// This face of a mesh uses a vertex number that does not exist.
    UnknownVertex(usize),
    /// This face of a mesh has the same vertices as another face.
    RepeatedFace(usize),
    /// The vertices of this face of a mesh are not in one plane.
    FaceNotFlat(usize),
    /// The outline of this face of a mesh crosses or touches itself.
    SelfIntersectingFace(usize),
    /// The area of all the faces of a mesh is zero.
    FlatMesh,
    /// A mesh has no interior, because it is not closed. The edge between
    /// these two vertices belongs to an odd number of faces.
    OpenMesh([usize; 2]),
    /// A closed mesh holds no volume, or it is too thin for its size.
    NoVolume,
    /// The points for a convex hull are in one plane, or there are fewer
    /// than 4.
    FlatHull,
    /// Nothing is left of a combination of shapes, or too little to find
    /// points in it.
    NothingLeft,
    /// The surface of a combination is too small, compared to the surfaces of
    /// its parts.
    SurfaceTooSmall,
    /// A part of a combination has no thickness, or it is too thin for the
    /// size of all the parts and for their distance from 0.
    PartTooThin,
    /// The sizes of the parts of a combination are too large or too small for
    /// an `f64`.
    SizesOutOfRange,
    /// Too many combinations are inside each other.
    TooManyLevels,
    /// The distance to join the vertices of a mesh is not a finite number
    /// greater than 0, or it is not smaller than the mesh.
    InvalidJoinDistance,
    /// These two vertices of a mesh are farther apart than the distance to
    /// join them. But another vertex is close to both.
    LongChain([usize; 2]),
    /// When the close vertices of a mesh are joined, this face gets the same
    /// vertices as another face.
    JoinedFaces(usize),
    /// The hole of a mesh at the edge between these two vertices could not be
    /// closed. Seen from its front, its outline crosses or touches itself.
    HoleNotClosed([usize; 2]),
    /// Nothing tells which side of a part of a mesh is outside. The edge
    /// between these two vertices is in this part.
    UnclearDirections([usize; 2]),
}

impl fmt::Display for ShapeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::InvalidRadius => "radius must be a finite number greater than 0",
            Self::InvalidRadii => "radii must contain only finite numbers greater than 0",
            Self::MinorRadiusTooLarge => {
                "the minor radius of a torus must not be larger than its major radius"
            }
            Self::InvalidHeight => "height must be a finite number greater than 0",
            Self::InvalidSize => "size must contain only finite numbers greater than 0",
            Self::InvalidCenter => "center must contain only finite numbers",
            Self::TooFarFromZero => {
                "the center is too far from 0 for the size of the shape: numbers are rounded, so \
                 only a few places are left for the points. Move the shape closer to 0"
            }
            Self::InvalidVertex => "vertices must contain only finite numbers",
            Self::FlatTriangle => "the 3 vertices of a triangle must not be on one line",
            Self::FlatTetrahedron => "the 4 vertices of a tetrahedron must not be in one plane",
            Self::TooFewVertices => "a polygon must have at least 3 vertices",
            Self::FlatPolygon => {
                "the area of a polygon must not be zero: its vertices are on one line"
            }
            Self::SelfIntersectingPolygon => {
                "the outline of a polygon must not cross or touch itself, or repeat a vertex"
            }
            Self::HoleOutside => "each hole of a polygon must be inside its outline",
            Self::TouchingHoles => {
                "the holes of a polygon must not touch or overlap each other, or touch the outline"
            }
            Self::NoFaces => "a mesh must have at least one face",
            Self::TooFewFaceVertices(face) => {
                return write!(f, "face {face} of the mesh must have at least 3 vertices")
            }
            Self::UnknownVertex(face) => {
                return write!(
                    f,
                    "face {face} of the mesh uses a vertex that does not exist"
                )
            }
            Self::RepeatedFace(face) => {
                return write!(
                    f,
                    "face {face} of the mesh has the same vertices as another face"
                )
            }
            Self::FaceNotFlat(face) => {
                return write!(
                    f,
                    "face {face} of the mesh is not flat: cut it into triangles"
                )
            }
            Self::SelfIntersectingFace(face) => {
                return write!(
                    f,
                    "the outline of face {face} of the mesh must not cross or touch itself"
                )
            }
            Self::FlatMesh => "the total area of the faces of a mesh must not be zero",
            Self::OpenMesh([from, to]) => {
                return write!(
                    f,
                    "the mesh is not closed, so it has no interior: the edge between vertices \
                     {from} and {to} must belong to 2 faces, or to another even number of \
                     faces. If there is only a small crack, join the corners on its two sides. \
                     If faces are missing, add them"
                )
            }
            Self::NoVolume => "the mesh holds no volume, or it is too thin for its size",
            Self::FlatHull => {
                "a convex hull needs at least 4 points, and they must not all be in one plane"
            }
            Self::NothingLeft => {
                "nothing is left of this combination of shapes, or too little to find points in it"
            }
            Self::SurfaceTooSmall => {
                "the surface of this combination is too small, compared to the surfaces of its \
                 parts: use smaller parts"
            }
            Self::PartTooThin => {
                "a part of this combination has no thickness, or it is too thin for the size of \
                 all the parts and for their distance from 0"
            }
            Self::SizesOutOfRange => {
                "the parts of this combination are too large or too small: use another unit"
            }
            Self::TooManyLevels => "too many combinations are inside each other",
            Self::InvalidJoinDistance => {
                "the distance to join corners must be a finite number greater than 0, and smaller \
                 than the mesh"
            }
            Self::LongChain([first, second]) => {
                return write!(
                    f,
                    "vertices {first} and {second} of the mesh are too far apart to be joined, but \
                     another vertex is close to both: try a larger distance to join all of them, \
                     or a smaller one"
                )
            }
            Self::JoinedFaces(face) => {
                return write!(
                    f,
                    "face {face} of the mesh gets the same vertices as another face when the close \
                     corners are joined: a part of the mesh is too thin for this distance, so try \
                     a smaller one. If two parts of the mesh touch there, fill the overlaps"
                )
            }
            Self::HoleNotClosed([from, to]) => {
                return write!(
                    f,
                    "the hole at the edge between vertices {from} and {to} of the mesh could not \
                     be closed, because its outline crosses or touches itself: if it is a crack, \
                     join the close corners, and if not, add the missing faces"
                )
            }
            Self::UnclearDirections([from, to]) => {
                return write!(
                    f,
                    "nothing tells which side is outside for the part of the mesh with vertices \
                     {from} and {to}: turn all the faces of each part outward, and the faces of a \
                     cavity toward the cavity"
                )
            }
        };
        f.write_str(text)
    }
}

impl std::error::Error for ShapeError {}

fn is_length(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

pub(crate) fn check_size(size: &[f64]) -> Result<(), ShapeError> {
    if size.iter().all(|s| is_length(*s)) {
        Ok(())
    } else {
        Err(ShapeError::InvalidSize)
    }
}

pub(crate) fn check_radius(radius: f64) -> Result<(), ShapeError> {
    if is_length(radius) {
        Ok(())
    } else {
        Err(ShapeError::InvalidRadius)
    }
}

pub(crate) fn check_radii(radii: &[f64]) -> Result<(), ShapeError> {
    if radii.iter().all(|r| is_length(*r)) {
        Ok(())
    } else {
        Err(ShapeError::InvalidRadii)
    }
}

pub(crate) fn check_height(height: f64) -> Result<(), ShapeError> {
    if is_length(height) {
        Ok(())
    } else {
        Err(ShapeError::InvalidHeight)
    }
}

pub(crate) fn check_center(center: &[f64]) -> Result<(), ShapeError> {
    if center.iter().all(|c| c.is_finite()) {
        Ok(())
    } else {
        Err(ShapeError::InvalidCenter)
    }
}

pub(crate) fn check_vertices<const D: usize>(vertices: &[[f64; D]]) -> Result<(), ShapeError> {
    if vertices.iter().flatten().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(ShapeError::InvalidVertex)
    }
}
