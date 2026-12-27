//! Lists what STEP files hold: solids, faces, edges, and what was not read.
use std::collections::BTreeMap;
use step_io::scene::{CurveKind, SurfaceKind};

fn main() {
    for path in std::env::args().skip(1) {
        let start = std::time::Instant::now();
        let (model, report) = step_io::read(std::fs::File::open(&path).unwrap()).unwrap();
        let time = start.elapsed();
        let scene = model.scene();
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        let mut add = |name: String| *counts.entry(name).or_default() += 1;
        for solid in scene.all_solids() {
            add("solid".into());
            solid.voids().for_each(|_| add("void".into()));
            for face in solid.faces() {
                let kind = face.surface().kind();
                let name = match kind {
                    SurfaceKind::Plane(_) => "plane",
                    SurfaceKind::Cylindrical(_) => "cylinder",
                    SurfaceKind::Conical(_) => "cone",
                    SurfaceKind::Spherical(_) => "sphere",
                    SurfaceKind::Toroidal(_) => "torus",
                    _ => "other surface",
                };
                add(name.into());
                for bound in face.bounds() {
                    if bound.vertex().is_some() {
                        add("vertex loop".into());
                    }
                    for edge in bound.edges() {
                        let name = match edge.curve().kind() {
                            CurveKind::Line(_) => "line",
                            CurveKind::Circle(_) => "circle",
                            CurveKind::Ellipse(_) => "ellipse",
                            CurveKind::BSplineWithKnots(_) => "spline",
                            _ => "other curve",
                        };
                        add(name.into());
                    }
                }
            }
        }
        let units = scene.units();
        let length = units.length.map(|u| u.name);
        let angle = units.angle.map(|u| u.name);
        let mut dropped: BTreeMap<String, usize> = BTreeMap::new();
        for (_, reason) in &report.dropped {
            *dropped.entry(reason.to_string()).or_default() += 1;
        }
        let file = path.rsplit('/').next().unwrap();
        println!("{file} {time:.0?} {length:?} {angle:?} precision {:?}\n   {counts:?}\n   dropped {dropped:?} warnings {:?}",
            units.precision, scene.warnings().len());
    }
}
