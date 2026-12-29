use std::{fmt::Debug, sync::Arc};

use crate::{
    flat::{cross, minus, scale, surrounds},
    math::length,
    Combined, Shape, ShapeError, Uniform,
};

/// A shape that also knows which points it holds, and how large it is.
///
/// All the shapes of this crate are regions. [`Combined`] makes a new shape
/// from two regions.
///
/// "Size" has a meaning in 2D and in 3D:
///
/// | | in 2D | in 3D |
/// | --- | --- | --- |
/// | size of the interior | area | volume |
/// | size of the surface | length of the outline | area |
///
/// [`Triangle3D`](crate::Triangle3D) is flat, so its sizes are an area and a
/// length.
///
/// A size too large for an `f64` is infinite, and a size too small is 0.
///
/// ```
/// use ubiquitous_umbrella::{Cuboid, Region};
///
/// let cuboid = Cuboid::new([2.0, 3.0, 4.0], [1.0, 0.0, 0.0])?;
/// assert!(cuboid.contains([1.9, 0.0, 0.0]));
/// assert!(!cuboid.contains([2.1, 0.0, 0.0]));
/// assert_eq!(cuboid.bounds(), [[0.0, -1.5, -2.0], [2.0, 1.5, 2.0]]);
/// assert_eq!(cuboid.interior_size(), Some(24.0));
/// assert_eq!(cuboid.surface_size(), Some(52.0));
/// # Ok::<(), ubiquitous_umbrella::ShapeError>(())
/// ```
pub trait Region<const D: usize>: Shape<D> + Debug + Send {
    /// Tells if a point is inside the shape.
    ///
    /// Very close to the boundary, rounding can give one answer or the other.
    /// A point with a coordinate that is not a number is never inside.
    ///
    /// A shape without an interior holds no point: an open
    /// [`Mesh`](crate::Mesh), and also a [`Triangle3D`](crate::Triangle3D),
    /// because it has no thickness.
    fn contains(&self, p: [f64; D]) -> bool;

    /// Returns the lowest and the highest corner of a box around the shape.
    ///
    /// It is the smallest box with sides along the axes. Only for a
    /// [`Combined`] shape and a [`Formula`](crate::Formula), the box can be
    /// larger than needed.
    fn bounds(&self) -> [[f64; D]; 2];

    /// Returns the size of the interior: an area in 2D, and a volume in 3D.
    ///
    /// It is `None` when no exact size is known. This is the case for a
    /// [`Combined`] shape, for a [`Formula`](crate::Formula), and for most of
    /// the [`Mesh`](crate::Mesh)es that have an interior. It is known for a mesh from
    /// [`Mesh::convex_hull`](crate::Mesh::convex_hull), for most thin ones, and
    /// for one that boxes can fill exactly. See
    /// [`Region::interior_size_bounds`] for the others.
    fn interior_size(&self) -> Option<f64>;

    /// Returns two numbers. The size of the interior is never below the first
    /// one, and never above the second one, except for rounding.
    ///
    /// Both are the same when the exact size is known.
    fn interior_size_bounds(&self) -> [f64; 2] {
        self.interior_size()
            .map_or([0.0, f64::INFINITY], |size| [size; 2])
    }

    /// Returns the size of the surface: a length in 2D, and an area in 3D.
    ///
    /// It is `None` for a [`Combined`] shape, for a
    /// [`Formula`](crate::Formula), and for a [`Mesh`](crate::Mesh) with faces
    /// that are partly hidden inside another part.
    fn surface_size(&self) -> Option<f64>;

    /// Tries once to make a point inside the shape. A combination needs this.
    ///
    /// The points that it gives must be uniform. The chance to get one must be
    /// the size of the interior divided by [`Region::interior_cover`].
    fn interior_candidate(&self, random: &mut Uniform) -> Option<[f64; D]> {
        Some(self.interior_point(random))
    }

    /// The size of the space in which [`Region::interior_candidate`] looks for
    /// points. It is infinite when it is not known.
    fn interior_cover(&self) -> f64 {
        self.interior_size().unwrap_or(f64::INFINITY)
    }

    /// Tries once to make a point on the surface, with the unit normal there.
    /// A combination needs this.
    ///
    /// The normal is at right angles to the surface. It can point to the
    /// inside or to the outside. For a `Triangle3D`, it is in the plane of the
    /// triangle.
    ///
    /// The points that it gives must be uniform. The chance to get one must be
    /// the size of the surface divided by [`Region::surface_cover`].
    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; D], [f64; D])>;

    /// The size of the space in which [`Region::surface_candidate`] looks for
    /// points. It is infinite when it is not known.
    fn surface_cover(&self) -> f64 {
        self.surface_size().unwrap_or(f64::INFINITY)
    }

    /// Lets a combination look into another one.
    #[doc(hidden)]
    fn as_combined(&self) -> Option<&Combined<D>> {
        None
    }
}

/// A shared shape is a shape too.
impl<const D: usize, S: Shape<D> + Send + ?Sized> Shape<D> for Arc<S> {
    fn check_interior(&self) -> Result<(), ShapeError> {
        (**self).check_interior()
    }

    #[inline]
    fn interior_point(&self, random: &mut Uniform) -> [f64; D] {
        (**self).interior_point(random)
    }

    #[inline]
    fn surface_point(&self, random: &mut Uniform) -> [f64; D] {
        (**self).surface_point(random)
    }

    // Without these two, a shared shape would lose its fast way to make many
    // points.
    fn interior_points(&self, random: &mut Uniform, out: &mut [[f64; D]]) {
        (**self).interior_points(random, out);
    }

    fn surface_points(&self, random: &mut Uniform, out: &mut [[f64; D]]) {
        (**self).surface_points(random, out);
    }

    fn fill_interior_even(&self, out: &mut [[f64; D]], seed: u64) {
        (**self).fill_interior_even(out, seed);
    }

    fn fill_surface_even(&self, out: &mut [[f64; D]], seed: u64) {
        (**self).fill_surface_even(out, seed);
    }
}

impl<const D: usize, S: Region<D> + ?Sized> Region<D> for Arc<S> {
    fn contains(&self, p: [f64; D]) -> bool {
        (**self).contains(p)
    }

    fn bounds(&self) -> [[f64; D]; 2] {
        (**self).bounds()
    }

    fn interior_size(&self) -> Option<f64> {
        (**self).interior_size()
    }

    fn interior_size_bounds(&self) -> [f64; 2] {
        (**self).interior_size_bounds()
    }

    fn surface_size(&self) -> Option<f64> {
        (**self).surface_size()
    }

    fn interior_candidate(&self, random: &mut Uniform) -> Option<[f64; D]> {
        (**self).interior_candidate(random)
    }

    fn interior_cover(&self) -> f64 {
        (**self).interior_cover()
    }

    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; D], [f64; D])> {
        (**self).surface_candidate(random)
    }

    fn surface_cover(&self) -> f64 {
        (**self).surface_cover()
    }

    fn as_combined(&self) -> Option<&Combined<D>> {
        (**self).as_combined()
    }
}

/// Checks that a shape is not too far from 0 for its size.
///
/// Far from 0, the numbers that an `f64` can hold are far from each other. A
/// sphere with a radius of 1 at 1e16 is only one place, so all its points are
/// the same. This accepts a shape when there are at least 2^20 places, about a
/// million, across its width. Rounding then moves a point by less than one
/// millionth of the width. Fewer than about 10^12 points cannot show it.
pub(crate) fn check_distance(center: &[f64], widths: &[f64]) -> Result<(), ShapeError> {
    // The places near a number c are at most |c| / 2^52 apart.
    const MOST_WIDTHS: f64 = (1u64 << 32) as f64;
    let mut axes = center.iter().zip(widths);
    if axes.all(|(center, width)| center.abs() <= width * MOST_WIDTHS) {
        Ok(())
    } else {
        Err(ShapeError::TooFarFromZero)
    }
}

/// The box that goes from `center - half` to `center + half`.
pub(crate) fn box_at<const D: usize>(center: [f64; D], half: [f64; D]) -> [[f64; D]; 2] {
    [
        std::array::from_fn(|i| center[i] - half[i]),
        std::array::from_fn(|i| center[i] + half[i]),
    ]
}

/// The smallest box around some points.
pub(crate) fn box_around<'a, const D: usize>(
    points: impl IntoIterator<Item = &'a [f64; D]>,
) -> [[f64; D]; 2] {
    let start = [[f64::INFINITY; D], [f64::NEG_INFINITY; D]];
    points.into_iter().fold(start, |[low, high], p| {
        [
            std::array::from_fn(|i| low[i].min(p[i])),
            std::array::from_fn(|i| high[i].max(p[i])),
        ]
    })
}

pub(crate) fn is_in_box<const D: usize>([low, high]: [[f64; D]; 2], p: [f64; D]) -> bool {
    (0..D).all(|i| low[i] <= p[i] && p[i] <= high[i])
}

/// Gives a vector a length of 1. The zero vector becomes the first axis.
#[inline]
pub(crate) fn unit<const D: usize>(v: [f64; D]) -> [f64; D] {
    let largest = v.iter().fold(0.0f64, |max, x| max.max(x.abs()));
    if largest == 0.0 {
        return along(0, 1.0);
    }
    let v = v.map(|x| x / largest);
    let length = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    v.map(|x| x / length)
}

/// The unit vector along an axis, with the sign of `sign`.
#[inline]
pub(crate) fn along<const D: usize>(axis: usize, sign: f64) -> [f64; D] {
    let mut v = [0.0; D];
    v[axis] = 1.0f64.copysign(sign);
    v
}

/// The product of 3 lengths. The order avoids a middle result that is too
/// large or too small.
pub(crate) fn product([a, b, c]: [f64; 3]) -> f64 {
    let low = a.min(b).min(c);
    let middle = a.min(b).max(a.max(b).min(c));
    let high = a.max(b).max(c);
    low * high * middle
}

/// A normal of a straight edge in 2D.
#[inline]
pub(crate) fn edge_normal([from, to]: [[f64; 2]; 2]) -> [f64; 2] {
    // Half of a distance cannot overflow.
    let [x, y] = [0, 1].map(|i| to[i] / 2.0 - from[i] / 2.0);
    unit([y, -x])
}

/// The length of a straight edge.
pub(crate) fn edge_length<const D: usize>([from, to]: [[f64; D]; 2]) -> f64 {
    length::<D>(std::array::from_fn(|i| to[i] - from[i]))
}

/// The edges of a triangle.
pub(crate) fn edges_of<const D: usize>([a, b, c]: [[f64; D]; 3]) -> [[[f64; D]; 2]; 3] {
    [[a, b], [b, c], [c, a]]
}

/// The area of a triangle in 3D.
pub(crate) fn triangle_size(mut triangle: [[f64; 3]; 3]) -> f64 {
    let power = scale(&mut triangle);
    let [a, b, c] = triangle;
    length(cross(minus(b, a), minus(c, a))) / 2.0 * power * power
}

/// A normal of a triangle in 3D.
#[inline]
pub(crate) fn triangle_normal(mut triangle: [[f64; 3]; 3]) -> [f64; 3] {
    scale(&mut triangle);
    let [a, b, c] = triangle;
    unit(cross(minus(b, a), minus(c, a)))
}

/// Tells if a point is inside closed outlines, given by all their edges. The
/// answer is exact. The edges can be huge or tiny.
pub(crate) fn is_in_outline(edges: impl IntoIterator<Item = [[f64; 2]; 2]>, p: [f64; 2]) -> bool {
    let mut inside = false;
    for [a, b] in edges {
        if (a[0] > p[0]) != (b[0] > p[0]) {
            inside ^= if p[1] > a[1].max(b[1]) {
                true
            } else if p[1] < a[1].min(b[1]) {
                false
            } else {
                let mut near = [a, b, p];
                scale(&mut near);
                surrounds([[near[0], near[1]]], near[2])
            };
        }
    }
    inside
}
