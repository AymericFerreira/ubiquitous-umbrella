//! Reads STEP files, and compares each solid with the same shape made with
//! this crate.
#![cfg(feature = "step")]

mod solids;
mod writer;

use solids::Side;
use ubiquitous_umbrella::{
    CadSolid, Combined, Cone, Cuboid, Cylinder, Formula, Region, Shape, Sphere, StepError,
    StepFile, Torus,
};
use writer::{axes, Axes, Curve, Loop, Point, Pose, Surface, Writer};

const N: usize = 100_000;

/// Counts the points in the cells of a grid.
fn counts(points: &[Point], [low, high]: [Point; 2]) -> Vec<f64> {
    const SIDE: usize = 7;
    let mut counts = vec![0.0; SIDE.pow(3)];
    for p in points {
        let cell = (0..3).fold(0, |cell, i| {
            let place = (p[i] - low[i]) / (high[i] - low[i]) * SIDE as f64;
            cell * SIDE + (place.max(0.0) as usize).min(SIDE - 1)
        });
        counts[cell] += 1.0;
    }
    counts
}

/// Checks that two lists of points come from the same distribution.
fn assert_same_spread(a: &[Point], b: &[Point], bounds: [Point; 2], name: &str) {
    let pairs = counts(a, bounds).into_iter().zip(counts(b, bounds));
    let pairs: Vec<_> = pairs.filter(|(a, b)| a + b > 20.0).collect();
    let chi2: f64 = pairs.iter().map(|(a, b)| (a - b).powi(2) / (a + b)).sum();
    let cells = pairs.len() as f64;
    let deviations = (chi2 - cells) / (2.0 * cells).sqrt();
    assert!(deviations < 5.0, "{name}: {deviations} deviations");
}

/// Compares a solid of a file with the same shape.
fn compare(name: &str, solid: &CadSolid, pose: &Pose, shape: &impl Region<3>) {
    let bounds @ [low, high] = shape.bounds();
    let undo =
        |points: Vec<Point>| -> Vec<Point> { points.into_iter().map(|p| pose.undo(p)).collect() };

    let [solid_low, solid_high] = solid.bounds();
    let inside = solid.sample_interior(N, 1);
    let border = solid.sample_surface(N, 2);
    for p in inside.iter().chain(&border) {
        assert!(
            (0..3).all(|i| solid_low[i] <= p[i] && p[i] <= solid_high[i]),
            "{name}"
        );
    }
    let (inside, border) = (undo(inside), undo(border));
    assert_same_spread(&inside, &shape.sample_interior(N, 3), bounds, name);
    assert_same_spread(&border, &shape.sample_surface(N, 4), bounds, name);

    // Both must agree on points everywhere in a larger box.
    let size = [0, 1, 2].map(|i| 1.2 * (high[i] - low[i]));
    let middle = [0, 1, 2].map(|i| f64::midpoint(low[i], high[i]));
    let wrong = Cuboid::new(size, middle)
        .unwrap()
        .sample_interior(N, 5)
        .into_iter()
        .filter(|p| solid.contains(pose.place(*p)) != shape.contains(*p))
        .count();
    assert_eq!(wrong, 0, "{name}");

    // A tiny step away from a point of the surface must go in or out.
    let step = 1e-9;
    let far = border.iter().filter(|p| {
        let near = (0..6).map(|i| {
            let mut q = **p;
            q[i % 3] += if i < 3 { step } else { -step };
            shape.contains(q)
        });
        let count = near.filter(|is_inside| *is_inside).count();
        count == 0 || count == 6
    });
    assert_eq!(far.count(), 0, "{name}: points are not on the surface");
}

/// Writes a solid in many ways, reads each one, and compares it.
fn check(
    name: &str,
    write: impl Fn(&mut Writer) -> Vec<usize> + Sync,
    shape: &(impl Region<3> + Sync),
) {
    for seed in 0..8 {
        let mut w = Writer::new(seed);
        if seed % 2 == 1 {
            w.pose = Pose::slanted();
        }
        if seed % 3 == 2 {
            w.angle = std::f64::consts::TAU / 360.0;
        }
        let pose = w.pose;
        let faces = write(&mut w);
        w.solid(name, &faces, &[]);
        let name = format!("{name}, seed {seed}");
        let file = StepFile::read(w.finish().as_bytes()).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(file.solids().len(), 1, "{name}");
        compare(&name, &file.solids()[0], &pose, shape);
    }
}

fn half(size: f64, center: Point) -> Cuboid {
    Cuboid::new([size; 3], center).unwrap()
}

#[test]
fn cylinders() {
    let shape = Cylinder::new(1.0, 2.0, [0.0, 0.0, 1.0]).unwrap();
    for (name, side) in [
        ("seam", Side::Seam),
        ("rings", Side::Rings),
        ("halves", Side::Halves),
        ("splines", Side::Splines),
    ] {
        let write = |w: &mut Writer| solids::round(w, [1.0; 2], [0.0, 2.0], side);
        check(&format!("cylinder, {name}"), write, &shape);
    }
}

#[test]
fn cones() {
    let cone = Cone::new(1.0, 2.0, [0.0, 0.0, 1.0]).unwrap();
    let cut = Combined::intersection(cone, half(3.0, [0.0, 0.0, -0.5])).unwrap();
    for (name, side) in [("seam", Side::Seam), ("rings", Side::Rings)] {
        let write = |w: &mut Writer| solids::round(w, [1.0, 0.0], [0.0, 2.0], side);
        check(&format!("cone, {name}"), write, &cone);
    }
    for (name, side) in [
        ("seam", Side::Seam),
        ("rings", Side::Rings),
        ("halves", Side::Halves),
        ("splines", Side::Splines),
    ] {
        let write = |w: &mut Writer| solids::round(w, [1.0, 0.5], [0.0, 1.0], side);
        check(&format!("cut cone, {name}"), write, &cut);
    }
}

#[test]
fn an_edge_can_be_an_ellipse() {
    let text = "max(x^2 + y^2 - 1, max(-z, z - 1 - x/2))";
    let shape = Formula::new(text, [-1.5, -1.5, -0.5], [1.5, 1.5, 2.0]).unwrap();
    check("slanted cut", solids::slanted_cut, &shape);
}

#[test]
fn balls() {
    let center = [0.5, 0.0, -1.0];
    let shape = Sphere::new(1.5, center).unwrap();
    for seam in [true, false] {
        let write = |w: &mut Writer| solids::ball(w, center, 1.5, seam, true);
        check(&format!("ball, seam {seam}"), write, &shape);
    }
}

#[test]
fn parts_of_balls() {
    let ball = Sphere::new(1.0, [0.0; 3]).unwrap();
    let dome = Combined::intersection(ball, half(2.0, [0.0, 0.0, 1.0])).unwrap();
    // The poles are in the face, out of it, on its border, or close to it.
    for axis in [
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.6, 0.0, 0.8],
        [0.8, 0.0, -0.6],
    ] {
        check(&format!("dome {axis:?}"), |w| solids::dome(w, axis), &dome);
    }
    let eighth = Combined::intersection(ball, half(2.0, [1.0; 3])).unwrap();
    check("eighth", solids::eighth, &eighth);
}

#[test]
fn tori() {
    let ring = Torus::new(2.0, 0.5, [0.0; 3]).unwrap();
    check("torus", solids::torus, &ring);
    let cut = Combined::intersection(ring, half(6.0, [0.0, 3.0, 0.0])).unwrap();
    check("half torus", solids::half_torus, &cut);
    let cut = Combined::intersection(ring, half(6.0, [0.0, 0.0, 3.0])).unwrap();
    check("sliced torus", solids::sliced_torus, &cut);
}

#[test]
fn boxes_with_holes() {
    let (low, high) = ([-1.0, -2.0, 0.0], [1.0, 2.0, 0.5]);
    let shape = Cuboid::new([2.0, 4.0, 0.5], [0.0, 0.0, 0.25]).unwrap();
    check("box", |w| solids::cuboid(w, low, high, None), &shape);
    let drill = Cylinder::new(0.6, 2.0, [0.0; 3]).unwrap();
    let drilled = Combined::difference(shape, drill).unwrap();
    let write = |w: &mut Writer| solids::cuboid(w, low, high, Some(0.6));
    check("drilled box", write, &drilled);
}

#[test]
fn cavities_can_point_in_both_directions() {
    let outside = half(2.0, [0.0; 3]);
    let balls = [([-0.5, 0.0, 0.0], 0.4), ([0.5, 0.2, 0.0], 0.3)];
    let [a, b] = balls.map(|(center, radius)| Sphere::new(radius, center).unwrap());
    let shape = Combined::difference(Combined::difference(outside, a).unwrap(), b).unwrap();
    for seed in 0..8 {
        let mut w = Writer::new(seed);
        let faces = solids::cuboid(&mut w, [-1.0; 3], [1.0; 3], None);
        let cavities: Vec<_> = balls
            .iter()
            .enumerate()
            .map(|(i, (center, radius))| {
                let is_out = seed >> i & 1 == 1;
                solids::ball(&mut w, *center, *radius, seed > 3, is_out)
            })
            .collect();
        w.solid("hollow", &faces, &cavities);
        let file = StepFile::read(w.finish().as_bytes()).unwrap();
        let name = format!("hollow, seed {seed}");
        compare(&name, &file.solids()[0], &Pose::NONE, &shape);
    }
}

/// A plate that is used twice, inside a part that is used twice too.
fn assembly() -> String {
    let mut w = Writer::new(0);
    let faces = solids::cuboid(&mut w, [0.0; 3], [3.0, 2.0, 1.0], None);
    let plate = w.solid("plate", &faces, &[]);
    let start = axes([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let item = w.axes(start);
    let plate = w.part(&[plate, item]);
    let (pair, all) = (w.part(&[item]), w.part(&[item]));
    // The second plate stands up: its x axis goes to z, and its z axis to y.
    let up = axes([10.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    w.put(&plate, &pair, start, start);
    w.put(&plate, &pair, start, up);
    w.put(&pair, &all, start, start);
    // The axes of the part that move do not need to be at 0.
    let from = axes([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let to = axes([0.0, 0.0, 100.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]);
    w.put(&pair, &all, from, to);
    w.finish()
}

#[test]
fn parts_come_at_their_places() {
    let file = StepFile::read(assembly().as_bytes()).unwrap();
    let mut found: Vec<_> = file
        .solids()
        .iter()
        .map(|solid| {
            assert_eq!(solid.name(), "plate");
            assert_eq!(solid.face_count(), 6);
            // The bounds can be a little too large.
            solid.bounds().map(|p| p.map(|v| v.round()))
        })
        .collect();
    found.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let expected = [
        // Turned by a quarter: x goes to y, and y to -x.
        [[-2.0, -1.0, 100.0], [0.0, 2.0, 101.0]],
        [[-1.0, 9.0, 100.0], [0.0, 11.0, 103.0]],
        [[0.0, 0.0, 0.0], [3.0, 2.0, 1.0]],
        [[10.0, 0.0, 0.0], [12.0, 1.0, 3.0]],
    ];
    assert_eq!(found, expected);
}

#[test]
fn copies_count_and_drawings_do_not() {
    let start = axes([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let away = axes([5.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let read = |to: &[Axes], drawings: usize, both: bool| {
        let mut w = Writer::new(0);
        let faces = solids::cuboid(&mut w, [0.0; 3], [1.0; 3], None);
        let solid = w.solid("", &faces, &[]);
        let part = w.part(&[solid]);
        if !to.is_empty() {
            let copies: Vec<_> = to.iter().map(|to| w.copy(&part, start, *to)).collect();
            let group = w.part(&copies);
            if both {
                // The products tell the places again. The group moves by 100.
                for to in to {
                    w.put(&part, &group, start, *to);
                }
                let item = w.axes(start);
                let all = w.part(&[item]);
                let far = axes([100.0, 0.0, 0.0], start.z, start.x);
                w.put(&group, &all, start, far);
            }
        }
        for i in 0..drawings {
            let shown = w.copy(&part, start, away);
            w.drawing(&[shown], i % 2 == 0);
        }
        let file = StepFile::read(w.finish().as_bytes()).unwrap();
        let lows = file.solids().iter().map(|s| s.bounds()[0][0].round());
        lows.collect::<Vec<_>>()
    };
    assert_eq!(read(&[], 0, false), [0.0]);
    assert_eq!(read(&[], 2, false), [0.0]);
    assert_eq!(read(&[away], 2, false), [5.0]);
    assert_eq!(read(&[start, away], 2, false), [0.0, 5.0]);
    assert_eq!(read(&[start, away], 0, true), [100.0, 105.0]);
}

/// The hashes were made once, like in `same_bits.rs`. Changing one changes
/// the points of every user.
#[test]
fn every_system_gives_the_same_bits() {
    type Write = fn(&mut Writer) -> Vec<usize>;
    let writers: [(&str, Write); 5] = [
        ("drilled box", |w| {
            solids::cuboid(w, [-1.0, -2.0, 0.0], [1.0, 2.0, 0.5], Some(0.6))
        }),
        ("slanted cut", solids::slanted_cut),
        ("splines", |w| {
            solids::round(w, [1.0; 2], [0.0, 2.0], Side::Splines)
        }),
        ("dome", |w| solids::dome(w, [0.6, 0.0, 0.8])),
        ("half torus", solids::half_torus),
    ];
    let hash = |points: Vec<Point>| {
        let values = points.iter().flatten();
        values.fold(0xcbf2_9ce4_8422_2325u64, |hash, v| {
            (hash ^ v.to_bits()).wrapping_mul(0x100_0000_01b3)
        })
    };
    let found = writers.map(|(name, write)| {
        let mut w = Writer::new(5);
        w.pose = Pose::slanted();
        let faces = write(&mut w);
        w.solid(name, &faces, &[]);
        let file = StepFile::read(w.finish().as_bytes()).unwrap();
        let solid = &file.solids()[0];
        let points = [
            solid.sample_interior(40_000, 7),
            solid.sample_surface(40_000, 7),
        ];
        (name, points.map(hash))
    });
    #[rustfmt::skip]
    let expected = [
        ("drilled box", [0xca35634ae7f5762a, 0x4d06cb2ed2bc7c61]),
        ("slanted cut", [0x5f89444e5cd8bb47, 0x834d2fa1c9885215]),
        ("splines", [0x0a33a99393f2285e, 0x85b15bea254873cc]),
        ("dome", [0x0190a66e8838a885, 0x530083472f920401]),
        ("half torus", [0x7838e6fdf9e9ea2f, 0x8020c4b46f5c4401]),
    ];
    assert_eq!(found, expected);
}

#[test]
fn a_solid_works_in_a_combination() {
    let mut w = Writer::new(3);
    let faces = solids::cuboid(&mut w, [-1.0; 3], [1.0; 3], Some(0.5));
    w.solid("drilled", &faces, &[]);
    let file = StepFile::read(w.finish().as_bytes()).unwrap();
    assert_eq!(file.unit(), Some("millimetre"));
    let solid = file.into_solids().remove(0);
    let ball = Sphere::new(1.0, [1.0; 3]).unwrap();
    let both = Combined::difference(solid, ball).unwrap();
    let drill = Cylinder::new(0.5, 3.0, [0.0; 3]).unwrap();
    let same = Combined::difference(half(2.0, [0.0; 3]), drill).unwrap();
    let same = Combined::difference(same, ball).unwrap();
    let bounds = same.bounds();
    let [a, b] = [both.sample_interior(N, 1), same.sample_interior(N, 2)];
    assert_same_spread(&a, &b, bounds, "interior");
    let [a, b] = [both.sample_surface(N, 1), same.sample_surface(N, 2)];
    assert_same_spread(&a, &b, bounds, "surface");
}

#[test]
fn points_do_not_depend_on_threads_or_on_the_request() {
    let mut w = Writer::new(1);
    let faces = solids::round(&mut w, [1.0, 0.5], [0.0, 1.0], Side::Rings);
    w.solid("", &faces, &[]);
    let text = w.finish();
    let run = |threads| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads);
        pool.build().unwrap().install(|| {
            let file = StepFile::read(text.as_bytes()).unwrap();
            let solid = &file.solids()[0];
            (
                solid.sample_interior(50_000, 7),
                solid.sample_surface(50_000, 7),
                file,
            )
        })
    };
    let long = run(1);
    let other = run(8);
    assert!(long.0 == other.0 && long.1 == other.1);
    let solid = &long.2.solids()[0];
    for n in [0, 1, 16_384, 16_385] {
        assert_eq!(solid.sample_interior(n, 7), long.0[..n]);
        assert_eq!(solid.sample_surface(n, 7), long.1[..n]);
    }
}

fn error(text: &str) -> StepError {
    StepFile::read(text.as_bytes()).unwrap_err()
}

#[test]
fn bad_files_give_an_error() {
    assert!(matches!(error("solid cube"), StepError::NotAStepFile(_)));
    assert!(matches!(error(""), StepError::NotAStepFile(_)));
    assert_eq!(error(&Writer::new(0).finish()), StepError::NoSolid);

    let with = |edit: &dyn Fn(&mut Vec<usize>, &mut Writer)| {
        let mut w = Writer::new(0);
        let mut faces = solids::cuboid(&mut w, [-1.0; 3], [1.0; 3], None);
        edit(&mut faces, &mut w);
        w.solid("", &faces, &[]);
        w.finish()
    };
    // A face is missing.
    let open = with(&|faces, _| {
        faces.pop();
    });
    assert_eq!(error(&open), StepError::NotClosed);
    // A plane without a border has no end.
    let endless = with(&|faces, w| {
        faces[0] = w.face(Surface::Plane([-1.0; 3], [-1.0, 0.0, 0.0]), true, &[]);
    });
    let found = error(&endless);
    assert!(matches!(found, StepError::BadFace { .. }), "{found}");
    // An edge that is not on its circle.
    let away = with(&|faces, w| {
        let a = [-1.0, 0.0, 0.0];
        let circle = Curve::Circle(axes([5.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), 1.0);
        let edge = w.edge(a, a, circle);
        let border = [Loop::Edges(vec![(edge, true)])];
        faces[0] = w.face(Surface::Plane([-1.0; 3], [-1.0, 0.0, 0.0]), true, &border);
    });
    assert_eq!(error(&away), StepError::NotClosed);

    // A part that contains itself.
    let mut w = Writer::new(0);
    let faces = solids::cuboid(&mut w, [0.0; 3], [1.0; 3], None);
    let solid = w.solid("", &faces, &[]);
    let (top, part) = (w.part(&[solid]), w.part(&[solid]));
    let start = axes([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    w.put(&part, &top, start, start);
    w.put(&part, &part, start, start);
    assert_eq!(error(&w.finish()), StepError::TooManyParts);
}

#[test]
fn free_surfaces_are_counted() {
    let mut w = Writer::new(0);
    let mut faces = solids::cuboid(&mut w, [-1.0; 3], [1.0; 3], None);
    let points = [0, 1, 2, 3].map(|i| {
        w.add(&format!(
            "CARTESIAN_POINT('',({}.0,{}.0,1.0))",
            i / 2,
            i % 2
        ))
    });
    let [a, b, c, d] = points;
    let surface = w.add(&format!(
        "B_SPLINE_SURFACE_WITH_KNOTS('',1,1,((#{a},#{b}),(#{c},#{d})),.UNSPECIFIED.,\
         .F.,.F.,.F.,(2,2),(2,2),(0.0,1.0),(0.0,1.0),.UNSPECIFIED.)"
    ));
    let start = [0.5, 0.0, 1.0];
    let circle = Curve::Circle(axes([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]), 0.5);
    let edge = w.edge(start, start, circle);
    let like = w.face(
        Surface::Plane(start, [0.0, 0.0, 1.0]),
        true,
        &[Loop::Edges(vec![(edge, true)])],
    );
    faces.push(like);
    w.solid("", &faces, &[]);
    // Use the free surface in place of the last plane.
    let text = w.finish();
    let line = text
        .lines()
        .find(|l| l.starts_with(&format!("#{like}=")))
        .unwrap();
    let plane = line.rsplit('#').next().unwrap().split(',').next().unwrap();
    let changed = line.replace(&format!("#{plane},.T."), &format!("#{surface},.T."));
    assert_ne!(line, changed);
    assert_eq!(
        error(&text.replace(line, &changed)),
        StepError::FreeSurfaces { faces: 1 }
    );
}
