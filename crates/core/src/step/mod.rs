mod curve;
mod error;
mod poly;
mod solid;
mod surface;
mod trim;

use std::{collections::HashSet, f64::consts::TAU};

use rayon::prelude::*;
use step_io::{
    model as m,
    scene::{self, CurveKind, SurfaceKind},
    Orientation, StepModel,
};

use crate::math::{length, sin_cos_turn};
use curve::{Curve, Edge, Spline};
pub use error::StepError;
pub use solid::CadSolid;
use solid::Face;
use surface::{Frame, Kind, Surface};
use trim::{Trim, TrimError};

type Point = [f64; 3];

/// Assemblies that are deeper than this are refused: they could contain
/// themselves.
const MOST_LEVELS: usize = 64;
/// The most solids to place, for the same reason.
const MOST_SOLIDS: usize = 10_000;

/// The solids of a STEP file, the format that most CAD programs can write.
///
/// ```no_run
/// use ubiquitous_umbrella::{Shape, StepFile};
///
/// let file = StepFile::read(&std::fs::read("part.step")?)?;
/// for solid in file.solids() {
///     let inside = solid.sample_interior(1000, 42);
///     let on_surface = solid.sample_surface(1000, 42);
/// }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// The points are on the exact surfaces of the file. No triangles are used.
/// The borders between the faces are as precise as the file: CAD programs
/// write edges that can be a little away from the faces.
///
/// # What is read
///
/// - Faces that are a plane, a cylinder, a cone, a sphere or a torus. A free
///   surface (a B-spline) is not supported yet, and gives a clear error.
/// - Edges that are a line, a circle, an ellipse or a B-spline.
/// - Cavities.
/// - Assemblies. Each part comes at its place, as many times as it is used.
///
/// Only solids are read. Open surfaces, triangles, colors and notes are not.
///
/// The numbers stay in the unit of the file. See [`StepFile::unit`].
#[derive(Debug, Clone)]
pub struct StepFile {
    solids: Vec<CadSolid>,
    unit: Option<String>,
}

impl StepFile {
    /// Reads the content of a STEP file, and prepares its solids.
    pub fn read(content: &[u8]) -> Result<Self, StepError> {
        let (model, report) =
            step_io::read(content).map_err(|error| StepError::NotAStepFile(error.to_string()))?;
        let scene = model.scene();
        let placed = placed_solids(&scene)?;
        if placed.is_empty() {
            return Err(StepError::NoSolid);
        }
        let reader = Reader {
            model: &model,
            radians: radians(&scene),
        };
        // Each solid is read only once, also when it is used many times.
        let solids = placed
            .iter()
            .map(|(solid, place)| Ok((solid.name(), reader.shells(solid, place)?)))
            .collect::<Result<Vec<_>, StepError>>()?;
        // A part of the file that could not be read can be a face.
        if let Some((id, reason)) = report.dropped.iter().find(|(_, r)| is_shape(&r.detail)) {
            return Err(StepError::BadEntity {
                id: *id,
                reason: reason.to_string(),
            });
        }
        let solids = solids
            .into_par_iter()
            .map(|(name, shells)| CadSolid::new(name, shells))
            .collect::<Result<_, _>>()?;
        let unit = scene.units().length.map(|unit| unit.name.to_lowercase());
        Ok(Self { solids, unit })
    }

    /// The solids, in the order of the file.
    pub fn solids(&self) -> &[CadSolid] {
        &self.solids
    }

    /// Gives the solids away.
    pub fn into_solids(self) -> Vec<CadSolid> {
        self.solids
    }

    /// The unit of all the lengths, such as `millimetre` or `inch`. It is
    /// `None` when the file does not tell it.
    pub fn unit(&self) -> Option<&str> {
        self.unit.as_deref()
    }
}

/// Tells if something that was not read can be a part of a solid.
fn is_shape(detail: &str) -> bool {
    [
        "FACE",
        "SHELL",
        "BREP",
        "EDGE",
        "LOOP",
        "SURFACE_WITH_KNOTS",
    ]
    .iter()
    .any(|word| detail.contains(word))
}

/// The number of radians in the angle unit of the file.
fn radians(scene: &scene::Scene<'_>) -> f64 {
    match scene.units().angle {
        // Files write this number with a few digits only.
        Some(unit) if unit.name.contains("DEG") => TAU / 360.0,
        Some(unit) => unit.to_si,
        None => 1.0,
    }
}

fn start() -> Frame {
    let frame = Frame::new([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    frame.expect("these axes are at right angles")
}

/// Follows a move from one place to another one.
fn moved(transform: Option<scene::Transform>, outer: &Frame) -> Result<Frame, StepError> {
    let to_frame = |place: scene::Placement| {
        Frame::new(place.origin, place.axis, place.ref_direction).ok_or(StepError::BadPlacement)
    };
    let Some(transform) = transform else {
        return Err(StepError::BadPlacement);
    };
    let (from, to) = (to_frame(transform.from)?, to_frame(transform.to)?);
    Ok(from.inverse().placed_in(&to).placed_in(outer))
}

/// Finds all the solids, with their places.
fn placed_solids<'m>(
    scene: &'m scene::Scene<'m>,
) -> Result<Vec<(scene::Solid<'m>, Frame)>, StepError> {
    let mut found = Vec::new();
    for root in scene.root_definitions() {
        add_part(&root, &start(), 0, &mut found)?;
    }
    let links = scene.model().ref_graph();
    // Another way to place parts. Those that are used inside another one come
    // with it.
    let instances: Vec<_> = scene
        .all_mapped_instances()
        .filter(|instance| is_in_shape(scene.model(), &links, instance.key()))
        .collect();
    let children = instances.iter().flat_map(|i| i.mapped_children());
    let inner: HashSet<_> = children.map(|child| child.key()).collect();
    for instance in &instances {
        if !inner.contains(&instance.key()) {
            add_instance(instance, &start(), 0, &mut found)?;
        }
    }
    let known: HashSet<_> = found.iter().map(|(solid, _)| solid.key()).collect();
    let others = scene
        .all_solids()
        .filter(|solid| !known.contains(&solid.key()));
    found.extend(others.map(|solid| (solid, start())));
    Ok(found)
}

/// Tells if a placed part belongs to a shape. Drawings and views also place
/// parts, to show them.
fn is_in_shape(model: &StepModel, links: &step_io::RefGraph, key: m::EntityKey) -> bool {
    links.referrers(key).iter().any(|user| match user {
        m::EntityKey::ComplexEntity(id) => {
            let parts = &model[*id].parts;
            let is_drawing = |p| matches!(p, &m::PartialEntity::DraughtingModel);
            let is_shape = |p| matches!(p, &m::PartialEntity::ShapeRepresentation);
            parts.iter().any(is_shape) && !parts.iter().any(is_drawing)
        }
        _ => user
            .keyword()
            .is_some_and(|name| name.ends_with("SHAPE_REPRESENTATION")),
    })
}

fn check_count(level: usize, count: usize) -> Result<(), StepError> {
    if level > MOST_LEVELS || count > MOST_SOLIDS {
        Err(StepError::TooManyParts)
    } else {
        Ok(())
    }
}

fn add_part<'m>(
    part: &scene::ProductDef<'m>,
    place: &Frame,
    level: usize,
    found: &mut Vec<(scene::Solid<'m>, Frame)>,
) -> Result<(), StepError> {
    check_count(level, found.len())?;
    found.extend(part.solids().map(|solid| (solid, *place)));
    for occurrence in part.occurrences() {
        if let Some(child) = occurrence.definition() {
            let place = moved(occurrence.transform(), place)?;
            add_part(&child, &place, level + 1, found)?;
        }
    }
    Ok(())
}

fn add_instance<'m>(
    instance: &scene::MappedInstance<'m>,
    place: &Frame,
    level: usize,
    found: &mut Vec<(scene::Solid<'m>, Frame)>,
) -> Result<(), StepError> {
    check_count(level, found.len())?;
    let solids: Vec<_> = instance.solids().collect();
    let children: Vec<_> = instance.mapped_children().collect();
    // Drawings and notes use this too, and their places are flat.
    if solids.is_empty() && children.is_empty() {
        return Ok(());
    }
    let place = moved(instance.transform(), place)?;
    found.extend(solids.into_iter().map(|solid| (solid, place)));
    for child in children {
        add_instance(&child, &place, level + 1, found)?;
    }
    Ok(())
}

/// Turns the entities of the file into faces.
struct Reader<'m> {
    model: &'m StepModel,
    radians: f64,
}

impl Reader<'_> {
    fn shells(&self, solid: &scene::Solid<'_>, place: &Frame) -> Result<Vec<Vec<Face>>, StepError> {
        let (outer, _) = solid.outer().ok_or(StepError::NotClosed)?;
        let mut free = 0;
        let mut shells = Vec::new();
        for shell in [outer]
            .into_iter()
            .chain(solid.voids().map(|(shell, _)| shell))
        {
            let mut faces = Vec::new();
            for face in shell.faces() {
                if is_free(&face.surface().kind()) {
                    free += 1;
                } else if free == 0 {
                    faces.push(self.face(&face, place)?);
                }
            }
            shells.push(faces);
        }
        if free > 0 {
            return Err(StepError::FreeSurfaces { faces: free });
        }
        Ok(shells)
    }

    fn face(&self, face: &scene::Face<'_>, place: &Frame) -> Result<Face, StepError> {
        let id = format!("{:?}", face.key());
        let bad = |reason: &'static str| StepError::BadFace {
            face: id.clone(),
            reason,
        };
        let surface = self.surface(&face.surface().kind(), place, &bad)?;
        let points_out = face.orientation() == Orientation::Forward;
        let mut loops = Vec::new();
        for bound in face.bounds() {
            // The tip of a cone, or a pole. The other borders tell the rest.
            if bound.vertex().is_some() {
                continue;
            }
            let mut edges = Vec::new();
            for (edge, way) in bound.oriented_edges() {
                let edge = self.edge(&edge, place, &bad)?;
                edges.push((edge, way == Orientation::Forward));
            }
            if edges.is_empty() {
                return Err(bad("a border has no edges"));
            }
            // Go around the face with the face on the left, seen from the
            // side of the normal of the surface.
            if (bound.orientation() == Orientation::Forward) != points_out {
                edges.reverse();
                for (_, is_forward) in &mut edges {
                    *is_forward = !*is_forward;
                }
            }
            loops.push(edges);
        }
        let trim = Trim::new(surface, loops).map_err(|error| {
            bad(match error {
                TrimError::Open => "it has no border, so it has no end",
                TrimError::Unclear => "its borders do not go around it",
            })
        })?;
        Ok(Face {
            surface,
            trim,
            points_out,
        })
    }

    fn surface(
        &self,
        kind: &SurfaceKind<'_>,
        place: &Frame,
        bad: &impl Fn(&'static str) -> StepError,
    ) -> Result<Surface, StepError> {
        let size = |v: f64| {
            if v.is_normal() && v > 0.0 {
                Ok(v)
            } else {
                Err(bad("a radius is not above 0"))
            }
        };
        let (position, kind) = match kind {
            SurfaceKind::Plane(s) => (&s.position, Kind::Plane),
            SurfaceKind::Cylindrical(s) => {
                let radius = size(s.radius)?;
                (&s.position, Kind::Cylinder { radius })
            }
            SurfaceKind::Conical(s) => {
                let turn = s.semi_angle * self.radians / TAU;
                if !(1e-9..0.25 - 1e-9).contains(&turn) || !(0.0..f64::MAX).contains(&s.radius) {
                    return Err(bad("the angle or the radius of the cone is not possible"));
                }
                let (sin, cos) = sin_cos_turn(turn);
                let radius = s.radius;
                (&s.position, Kind::Cone { radius, sin, cos })
            }
            SurfaceKind::Spherical(s) => {
                let radius = size(s.radius)?;
                (&s.position, Kind::Sphere { radius })
            }
            SurfaceKind::Toroidal(s) => {
                let (major, minor) = (size(s.major_radius)?, size(s.minor_radius)?);
                if minor > major {
                    return Err(bad("the tube of the torus runs into itself"));
                }
                (&s.position, Kind::Torus { major, minor })
            }
            _ => return Err(bad("this kind of surface is not supported")),
        };
        let m::Axis2Placement3dRef::Axis2Placement3d(id) = position else {
            return Err(bad("the place of the surface cannot be read"));
        };
        let frame = self
            .frame(*id)
            .ok_or_else(|| bad("the place of the surface is wrong"))?;
        let frame = frame.placed_in(place);
        Ok(Surface { frame, kind })
    }

    fn edge(
        &self,
        edge: &scene::Edge<'_>,
        place: &Frame,
        bad: &impl Fn(&'static str) -> StepError,
    ) -> Result<Edge, StepError> {
        let corner = |vertex: Option<scene::Vertex<'_>>| {
            let point = vertex.and_then(|v| v.point()).map(|p| p.xyz());
            point
                .filter(|p| p.iter().all(|v| v.is_finite()))
                .ok_or_else(|| bad("a corner cannot be read"))
        };
        let corners = [corner(edge.start())?, corner(edge.end())?];
        let is_same = match (edge.start(), edge.end()) {
            (Some(a), Some(b)) => a.key() == b.key(),
            _ => false,
        };
        let curve = self.curve(edge.curve(), place, bad)?;
        let corners = corners.map(|p| place.to_global(p));
        Edge::new(
            curve,
            corners,
            edge.same_sense(),
            is_same || corners[0] == corners[1],
        )
        .ok_or_else(|| bad("the corners of an edge are not on its curve"))
    }

    fn curve(
        &self,
        curve: scene::Curve<'_>,
        place: &Frame,
        bad: &impl Fn(&'static str) -> StepError,
    ) -> Result<Curve, StepError> {
        // A curve on a surface also has a curve in space.
        let curve = curve.curve_3d().unwrap_or(curve);
        let round = |position: &m::Axis2PlacementRef, sizes: [f64; 2]| {
            let m::Axis2PlacementRef::Axis2Placement3d(id) = position else {
                return Err(bad("the place of a circle cannot be read"));
            };
            let frame = self
                .frame(*id)
                .filter(|_| sizes.iter().all(|v| *v > 0.0 && v.is_finite()));
            let frame = frame.ok_or_else(|| bad("a circle or an ellipse is wrong"))?;
            Ok(Curve::Ellipse {
                frame: frame.placed_in(place),
                sizes,
            })
        };
        match curve.kind() {
            CurveKind::Line(_) => Ok(Curve::Line),
            CurveKind::Circle(c) => round(&c.position, [c.radius; 2]),
            CurveKind::Ellipse(c) => round(&c.position, [c.semi_axis_1, c.semi_axis_2]),
            CurveKind::Parabola(_) | CurveKind::Hyperbola(_) => {
                Err(bad("an edge is a parabola or a hyperbola"))
            }
            _ => {
                // These curves are B-splines in the file already, so this only
                // sorts the numbers.
                let spline = curve.to_nurbs().and_then(|c| {
                    let points: Vec<Point> = c
                        .control_points
                        .iter()
                        .map(|p| place.to_global(*p))
                        .collect();
                    Spline::new(c.degree, &points, &c.weights, c.knots)
                });
                spline
                    .map(Curve::Spline)
                    .ok_or_else(|| bad("the curve of an edge is not supported"))
            }
        }
    }

    fn frame(&self, id: m::Axis2Placement3dId) -> Option<Frame> {
        let place = &self.model[id];
        let m::CartesianPointRef::CartesianPoint(origin) = &place.location else {
            return None;
        };
        let origin = three(self.model[*origin].coordinates.iter().copied());
        let direction = |r: &m::DirectionRef| match r {
            m::DirectionRef::Direction(id) => {
                Some(three(self.model[*id].direction_ratios.iter().copied()))
            }
            m::DirectionRef::Complex(_) => None,
        };
        let z = match &place.axis {
            Some(axis) => direction(axis)?,
            None => [0.0, 0.0, 1.0],
        };
        let x = match &place.ref_direction {
            Some(x) => direction(x)?,
            // The standard says to use the y axis when z is along x. Some
            // files have a z that is only almost along x.
            None if length([z[1], z[2]]) < 1e-6 * z[0].abs() => [0.0, 1.0, 0.0],
            None => [1.0, 0.0, 0.0],
        };
        let is_fine = [origin, z, x].iter().flatten().all(|v| v.is_finite());
        is_fine.then(|| Frame::new(origin, z, x)).flatten()
    }
}

/// The first three numbers. The ones that are missing are 0.
fn three(mut values: impl Iterator<Item = f64>) -> Point {
    [(); 3].map(|()| values.next().unwrap_or(0.0))
}

/// Tells if a surface is not one of the five basic ones.
fn is_free(kind: &SurfaceKind<'_>) -> bool {
    !matches!(
        kind,
        SurfaceKind::Plane(_)
            | SurfaceKind::Cylindrical(_)
            | SurfaceKind::Conical(_)
            | SurfaceKind::Spherical(_)
            | SurfaceKind::Toroidal(_)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The random points of each face must agree with a formula that uses only
    /// its borders.
    #[test]
    fn faces_have_the_right_size() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../doc/files/plate.step");
        let file = StepFile::read(&std::fs::read(path).unwrap()).unwrap();
        for solid in file.solids() {
            for (kind, measured, cover, exact) in solid.face_sizes() {
                let share = (exact / cover).clamp(0.0, 1.0);
                let error = cover * (share * (1.0 - share) / 1e5).sqrt() + 1e-6 * exact;
                let deviations = (measured - exact) / error;
                assert!(deviations.abs() < 5.0, "{kind}: {measured} and {exact}");
            }
        }
        let area = |i: usize| -> f64 { file.solids()[i].face_sizes().iter().map(|f| f.3).sum() };
        let hole = TAU * 12.0 * 5.0 - TAU * 144.0;
        let plate = 2.0 * (2400.0 + 5.0 * (40.0 + 60.0)) + hole;
        assert!((area(0) / plate - 1.0).abs() < 1e-5, "{}", area(0));
        let pin = TAU * 11.0 * (30.0 + 11.0);
        assert!((area(1) / pin - 1.0).abs() < 1e-5, "{}", area(1));
    }
}
