mod curve;
mod error;
mod poly;
mod solid;
mod surface;
mod trim;

use std::{
    collections::{HashMap, HashSet},
    f64::consts::TAU,
};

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
const MOST_VISITS: usize = 100_000;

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

    /// All the solids. The order is always the same for the same file.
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
///
/// A file can place a part in two ways: with an occurrence of its product, or
/// with a copy (a `MAPPED_ITEM`) of its shape. Some files use both for the same
/// part.
struct Placer<'m> {
    /// The copies in the shapes of each part.
    copies: HashMap<m::EntityKey, Vec<scene::MappedInstance<'m>>>,
    found: Vec<(scene::Solid<'m>, Frame)>,
    /// The number of parts and copies until now.
    visits: usize,
}

fn placed_solids<'m>(
    scene: &'m scene::Scene<'m>,
) -> Result<Vec<(scene::Solid<'m>, Frame)>, StepError> {
    let model = scene.model();
    let links = model.ref_graph();
    let instances: Vec<_> = scene
        .all_mapped_instances()
        .map(|instance| (instance, shapes_with(model, &links, instance.key())))
        .filter(|(_, shapes)| !shapes.is_empty())
        .collect();
    let mut placer = Placer {
        copies: HashMap::new(),
        found: Vec::new(),
        visits: 0,
    };
    let copied: HashSet<_> = instances
        .iter()
        .filter_map(|(instance, _)| source_of(model, instance.key()))
        .collect();
    let parts: Vec<_> = scene.all_product_definitions().collect();
    let mut inner: HashSet<_> = instances
        .iter()
        .flat_map(|(instance, _)| instance.mapped_children())
        .map(|child| child.key())
        .collect();
    let mut only_copied = HashSet::new();
    for part in parts {
        let shapes = shapes_of(model, &links, part.key());
        let is_mine = |found: &[m::EntityKey]| found.iter().any(|shape| shapes.contains(shape));
        let mine: Vec<_> = instances
            .iter()
            .filter(|(_, found)| is_mine(found))
            .map(|(instance, _)| *instance)
            .collect();
        inner.extend(mine.iter().map(scene::MappedInstance::key));
        placer.copies.insert(part.key(), mine);
        if shapes.iter().any(|shape| copied.contains(shape)) {
            only_copied.insert(part.key());
        }
    }
    for root in scene.root_definitions() {
        // This one is only there to be copied into another part.
        if !only_copied.contains(&root.key()) || root.occurrences().next().is_some() {
            placer.add_part(&root, &start(), 0)?;
        }
    }
    for (instance, _) in &instances {
        if !inner.contains(&instance.key()) {
            placer.add_copy(instance, &start(), 0)?;
        }
    }
    let known: HashSet<_> = placer.found.iter().map(|(solid, _)| solid.key()).collect();
    let others = scene
        .all_solids()
        .filter(|solid| !known.contains(&solid.key()));
    placer.found.extend(others.map(|solid| (solid, start())));
    // The same solid can come twice at the same place, once for each way.
    let mut places: HashMap<_, Vec<Frame>> = HashMap::new();
    placer.found.retain(|(solid, place)| {
        let known = places.entry(solid.key()).or_default();
        let is_new = !known.iter().any(|other| other.is_like(place));
        known.push(*place);
        is_new
    });
    Ok(placer.found)
}

/// The shapes that have an item. Drawings and views also have copies of parts,
/// to show them, and these do not count.
fn shapes_with(
    model: &StepModel,
    links: &step_io::RefGraph,
    item: m::EntityKey,
) -> Vec<m::EntityKey> {
    let is_shape = |user: &m::EntityKey| match user {
        m::EntityKey::ComplexEntity(id) => {
            let parts = &model[*id].parts;
            let is_drawing = |p| matches!(p, &m::PartialEntity::DraughtingModel);
            let is_shape = |p| matches!(p, &m::PartialEntity::ShapeRepresentation);
            parts.iter().any(is_shape) && !parts.iter().any(is_drawing)
        }
        _ => user
            .keyword()
            .is_some_and(|name| name.ends_with("SHAPE_REPRESENTATION")),
    };
    let users = links.referrers(item).iter();
    users.copied().filter(is_shape).collect()
}

/// The shape that a copy is made from.
fn source_of(model: &StepModel, copy: m::EntityKey) -> Option<m::EntityKey> {
    let m::EntityKey::MappedItem(id) = copy else {
        return None;
    };
    let m::RepresentationMapRef::RepresentationMap(map) = &model[id].mapping_source else {
        return None;
    };
    Some(model[*map].mapped_representation.entity_key())
}

/// All the shapes of a part. The file can say that two shapes are the same.
fn shapes_of(
    model: &StepModel,
    links: &step_io::RefGraph,
    part: m::EntityKey,
) -> HashSet<m::EntityKey> {
    let mut waiting = Vec::new();
    for shape in links.referrers(part) {
        if shape.keyword() == Some("PRODUCT_DEFINITION_SHAPE") {
            for link in links.referrers(*shape) {
                if let m::EntityKey::ShapeDefinitionRepresentation(id) = link {
                    waiting.push(model[*id].used_representation.entity_key());
                }
            }
        }
    }
    let mut found = HashSet::new();
    while let Some(shape) = waiting.pop() {
        if !found.insert(shape) {
            continue;
        }
        for link in links.referrers(shape) {
            let m::EntityKey::ShapeRepresentationRelationship(id) = link else {
                continue;
            };
            // This one is the place of a part, and not the same shape.
            let is_place = links
                .referrers(*link)
                .iter()
                .any(|user| user.keyword() == Some("CONTEXT_DEPENDENT_SHAPE_REPRESENTATION"));
            if !is_place {
                let link = &model[*id];
                waiting.extend([link.rep_1.entity_key(), link.rep_2.entity_key()]);
            }
        }
    }
    found
}

impl<'m> Placer<'m> {
    fn visit(&mut self, level: usize) -> Result<(), StepError> {
        self.visits += 1;
        if level > MOST_LEVELS || self.visits > MOST_VISITS || self.found.len() > MOST_SOLIDS {
            Err(StepError::TooManyParts)
        } else {
            Ok(())
        }
    }

    fn add_part(
        &mut self,
        part: &scene::ProductDef<'m>,
        place: &Frame,
        level: usize,
    ) -> Result<(), StepError> {
        self.visit(level)?;
        self.found
            .extend(part.solids().map(|solid| (solid, *place)));
        for copy in self.copies.get(&part.key()).cloned().unwrap_or_default() {
            self.add_copy(&copy, place, level + 1)?;
        }
        for occurrence in part.occurrences() {
            if let Some(child) = occurrence.definition() {
                let place = moved(occurrence.transform(), place)?;
                self.add_part(&child, &place, level + 1)?;
            }
        }
        Ok(())
    }

    fn add_copy(
        &mut self,
        copy: &scene::MappedInstance<'m>,
        place: &Frame,
        level: usize,
    ) -> Result<(), StepError> {
        self.visit(level)?;
        let solids: Vec<_> = copy.solids().collect();
        let children: Vec<_> = copy.mapped_children().collect();
        // Other things can be copied too, and their places can be flat.
        if solids.is_empty() && children.is_empty() {
            return Ok(());
        }
        let place = moved(copy.transform(), place)?;
        self.found
            .extend(solids.into_iter().map(|solid| (solid, place)));
        for child in children {
            self.add_copy(&child, &place, level + 1)?;
        }
        Ok(())
    }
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
    use step_io::{
        build::{CurveInput, FaceBoundInput, Frame as At, Part, SurfaceInput},
        Orientation::{Forward, Reversed},
        StepBuilder,
    };

    use super::*;
    use crate::Region;

    const RADIUS: f64 = 2.0;
    const HEIGHT: f64 = 5.0;

    fn at(origin: Point, axis: Point, ref_dir: Point) -> At {
        At {
            origin,
            axis,
            ref_dir,
        }
    }

    /// A cylinder on the plane z = 0, in a part.
    fn add_pin(b: &mut StepBuilder) -> Part {
        let part = b.part("pin");
        let level = |z: f64| at([0.0, 0.0, z], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        let ends = [0.0, HEIGHT].map(|z| b.vertex([RADIUS, 0.0, z]).unwrap());
        let [bottom, top] = [0, 1].map(|i| {
            let circle = CurveInput::Circle(level(HEIGHT * i as f64), RADIUS);
            b.edge(ends[i], ends[i], circle).unwrap()
        });
        let seam = b.edge(ends[0], ends[1], CurveInput::Line).unwrap();
        let around = vec![
            (bottom, Forward),
            (seam, Forward),
            (top, Reversed),
            (seam, Reversed),
        ];
        let down = at([0.0; 3], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]);
        let faces = [
            (SurfaceInput::Cylinder(level(0.0), RADIUS), around),
            (SurfaceInput::Plane(down), vec![(bottom, Reversed)]),
            (SurfaceInput::Plane(level(HEIGHT)), vec![(top, Forward)]),
        ];
        let faces = faces.map(|(surface, edges)| {
            let border = vec![FaceBoundInput::outer(edges)];
            b.face(surface, Forward, border).unwrap()
        });
        b.solid(part, "pin", faces.to_vec()).unwrap();
        part
    }

    fn read(b: StepBuilder) -> StepFile {
        let mut text = Vec::new();
        step_io::write(&b.finish(), &mut text).unwrap();
        StepFile::read(&text).unwrap()
    }

    /// The random points of each face must agree with a formula that uses only
    /// its borders.
    #[test]
    fn faces_have_the_right_size() {
        let mut b = StepBuilder::new();
        add_pin(&mut b);
        let file = read(b);
        let mut area = 0.0;
        for (kind, measured, cover, exact) in file.solids()[0].face_sizes() {
            let share = (exact / cover).clamp(0.0, 1.0);
            let error = cover * (share * (1.0 - share) / 1e5).sqrt() + 1e-6 * exact;
            let deviations = (measured - exact) / error;
            assert!(deviations.abs() < 5.0, "{kind}: {measured} and {exact}");
            area += exact;
        }
        let expected = TAU * RADIUS * (HEIGHT + RADIUS);
        assert!((area / expected - 1.0).abs() < 1e-4, "{area} {expected}");
    }

    #[test]
    fn assemblies_of_another_writer() {
        let mut b = StepBuilder::new();
        let pin = add_pin(&mut b);
        let (pair, all) = (b.part("pair"), b.part("all"));
        let (x, z) = ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        b.place(pair, pin, at([0.0; 3], z, x)).unwrap();
        // This pin lies along the x axis.
        b.place(pair, pin, at([10.0, 0.0, 0.0], x, z)).unwrap();
        b.place(all, pair, at([0.0, 0.0, 100.0], z, x)).unwrap();
        b.place(all, pair, at([0.0, 0.0, 200.0], z, x)).unwrap();
        let file = read(b);
        let inside = [[0.0, 0.0, 4.9], [14.9, 0.0, 0.0]];
        let outside = [[0.0, 0.0, -0.1], [15.1, 0.0, 0.0]];
        assert_eq!(file.solids().len(), 4);
        for height in [100.0, 200.0] {
            let count = |p: Point| {
                let p = [p[0], p[1], p[2] + height];
                let solids = file.solids().iter();
                solids.filter(|solid| solid.contains(p)).count()
            };
            assert_eq!(inside.map(count), [1, 1]);
            assert_eq!(outside.map(count), [0, 0]);
        }
    }
}
