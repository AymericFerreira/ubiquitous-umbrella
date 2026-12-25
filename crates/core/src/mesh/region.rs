use super::{Interior, Mesh};
use crate::{
    flat::{pick, triangle_point},
    region::{box_around, triangle_normal, triangle_size},
    Region, Shape, Uniform,
};

impl Region<3> for Mesh {
    /// This follows the same rule as the interior points, also where parts
    /// overlap. Only the triangles near the point are tested.
    fn contains(&self, p: [f64; 3]) -> bool {
        let lookup = self.lookup.as_ref();
        lookup.is_some_and(|lookup| lookup.contains(p))
    }

    fn bounds(&self) -> [[f64; 3]; 2] {
        box_around(self.triangles.as_flattened())
    }

    /// It is 0 without an interior.
    fn interior_size(&self) -> Option<f64> {
        let [low, high] = self.interior_size_bounds();
        (low == high).then_some(low)
    }

    /// The boxes that are fully inside give the first number, and all the
    /// boxes give the second one. A convex hull and a thin mesh have no such
    /// boxes, and their volume is known.
    fn interior_size_bounds(&self) -> [f64; 2] {
        self.volume_bounds().unwrap_or([0.0; 2])
    }

    /// Faces that overlap count twice, like for the points. It is not known
    /// when some faces are partly inside another part.
    fn surface_size(&self) -> Option<f64> {
        self.hidden.is_none().then(|| self.surface_cover())
    }

    fn interior_candidate(&self, random: &mut Uniform) -> Option<[f64; 3]> {
        match &self.interior {
            Ok(Interior::Boxes(solid, power)) => {
                let p = solid.candidate(random)?;
                Some(p.map(|v| v * power))
            }
            Ok(Interior::Convex(..) | Interior::Pieces(..)) => Some(self.interior_point(random)),
            Err(_) => None,
        }
    }

    fn interior_cover(&self) -> f64 {
        self.interior_size_bounds()[1]
    }

    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; 3], [f64; 3])> {
        let (point, triangle) = match &self.hidden {
            Some(hidden) => self.visible_candidate(hidden, random)?,
            None => {
                let triangle = pick(&self.triangle_limits, random);
                (triangle_point(self.triangles[triangle], random), triangle)
            }
        };
        Some((point, triangle_normal(self.triangles[triangle])))
    }

    fn surface_cover(&self) -> f64 {
        self.triangles.iter().map(|t| triangle_size(*t)).sum()
    }
}
