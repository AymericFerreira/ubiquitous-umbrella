use super::{Interior, Mesh};
use crate::{
    flat::{pick, scale, triangle_point},
    hull::height,
    region::{box_around, triangle_normal, triangle_size},
    Region, Shape, Uniform,
};

impl Region<3> for Mesh {
    /// This follows the same rule as the interior points, also where parts
    /// overlap. Only the triangles near the point are tested.
    fn contains(&self, p: [f64; 3]) -> bool {
        let lookup = self.lookup.as_ref();
        lookup.is_some_and(|lookup| lookup.contains(&self.triangles, p))
    }

    fn bounds(&self) -> [[f64; 3]; 2] {
        box_around(self.triangles.as_flattened())
    }

    /// It is 0 without an interior.
    fn interior_size(&self) -> Option<f64> {
        match &self.interior {
            Ok(Interior::Convex(top, _)) => {
                let mut points = self.triangles.as_flattened().to_vec();
                points.push(*top);
                let power = scale(&mut points);
                let top = points[points.len() - 1];
                let (triangles, _) = points.as_chunks::<3>();
                let volume: f64 = triangles.iter().map(|t| height(*t, top).abs()).sum();
                Some(volume / 6.0 * power * power * power)
            }
            Ok(Interior::Boxes(..)) => None,
            Err(_) => Some(0.0),
        }
    }

    /// The boxes that are fully inside give the first number, and all the
    /// boxes give the second one.
    fn interior_size_bounds(&self) -> [f64; 2] {
        match &self.interior {
            Ok(Interior::Boxes(solid, power)) => {
                solid.size_bounds().map(|v| v * power * power * power)
            }
            _ => [self.interior_size().unwrap_or(0.0); 2],
        }
    }

    /// Faces that overlap count twice, like for the points.
    fn surface_size(&self) -> Option<f64> {
        Some(self.triangles.iter().map(|t| triangle_size(*t)).sum())
    }

    fn interior_candidate(&self, random: &mut Uniform) -> Option<[f64; 3]> {
        match &self.interior {
            Ok(Interior::Boxes(solid, power)) => {
                let p = solid.candidate(random)?;
                Some(p.map(|v| v * power))
            }
            Ok(Interior::Convex(..)) => Some(self.interior_point(random)),
            Err(_) => None,
        }
    }

    fn interior_cover(&self) -> f64 {
        self.interior_size_bounds()[1]
    }

    fn surface_candidate(&self, random: &mut Uniform) -> Option<([f64; 3], [f64; 3])> {
        let triangle = self.triangles[pick(&self.triangle_limits, random)];
        Some((triangle_point(triangle, random), triangle_normal(triangle)))
    }
}
