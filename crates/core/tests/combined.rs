use std::sync::Arc;

use ubiquitous_umbrella::{
    Capsule, Combined, Cuboid, Cylinder, Disk, Ellipsoid, Mesh, Polygon, Rectangle, Region, Shape,
    ShapeError, Sphere, Torus, Triangle3D,
};

fn ball(radius: f64, x: f64) -> Sphere {
    Sphere::new(radius, [x, 0.0, 0.0]).unwrap()
}

fn cube(size: f64, center: [f64; 3]) -> Cuboid {
    Cuboid::new([size; 3], center).unwrap()
}

/// ((a | b) - c) & d, with shapes of all kinds.
fn mixed() -> Combined<3> {
    let points = [[0.0; 3], [2.0, 0.1, 0.2], [0.3, 2.0, 0.1], [0.4, 0.2, 2.0]];
    let faces = [[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]];
    let mesh = Mesh::new(&points, &faces).unwrap();
    let ring = Torus::new(0.8, 0.3, [0.5; 3]).unwrap();
    let egg = Ellipsoid::new([0.4, 0.2, 0.9], [0.3; 3]).unwrap();
    let both = Combined::union(mesh, ring).unwrap();
    let rest = Combined::difference(both, egg).unwrap();
    Combined::intersection(rest, cube(2.0, [0.6; 3])).unwrap()
}

#[test]
fn points_do_not_depend_on_threads_or_on_the_request() {
    let shape = mixed();
    let run = |threads| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap()
            .install(|| {
                (
                    shape.sample_interior(50_000, 7),
                    shape.sample_surface(50_000, 7),
                )
            })
    };
    let long = run(1);
    assert_eq!(long, run(8));
    for n in [1, 16_384, 16_385] {
        assert_eq!(shape.sample_interior(n, 7), long.0[..n]);
        assert_eq!(shape.sample_surface(n, 7), long.1[..n]);
    }
    // Every point has its own random numbers.
    for mut points in [long.0, long.1] {
        points.sort_by(|p, q| p[0].total_cmp(&q[0]));
        assert!(points.windows(2).all(|pair| pair[0] != pair[1]));
    }
}

#[test]
fn a_combination_knows_its_points() {
    let shape = mixed();
    let [low, high] = shape.bounds();
    let interior = shape.sample_interior(20_000, 1);
    let surface = shape.sample_surface(20_000, 1);
    for p in interior.iter().chain(&surface) {
        assert!((0..3).all(|i| low[i] <= p[i] && p[i] <= high[i]), "{p:?}");
    }
    let wrong = interior.iter().filter(|p| !shape.contains(**p)).count();
    assert!(wrong <= 1, "{wrong} points are outside");

    let (a, b) = (ball(1.0, 0.0), ball(1.0, 1.0));
    let union = Combined::union(a, b).unwrap();
    let common = Combined::intersection(a, b).unwrap();
    let rest = Combined::difference(a, b).unwrap();
    for (x, expected) in [
        (-0.5, [true, false, true]),
        (0.5, [true, true, false]),
        (1.5, [true, false, false]),
        (2.5, [false, false, false]),
    ] {
        let p = [x, 0.0, 0.0];
        let found = [&union, &common, &rest].map(|shape| shape.contains(p));
        assert_eq!(found, expected, "{x}");
    }
    assert_eq!(union.bounds(), [[-1.0; 3], [2.0, 1.0, 1.0]]);
    assert_eq!(common.bounds(), [[0.0, -1.0, -1.0], [1.0; 3]]);
    assert_eq!(rest.bounds(), a.bounds());
}

#[test]
fn sizes_have_bounds() {
    let (large, small) = (cube(2.0, [0.0; 3]), cube(1.0, [1.0; 3]));
    let bounds = |shape: Result<Combined<3>, _>| {
        let shape: Combined<3> = shape.unwrap();
        assert_eq!((shape.interior_size(), shape.surface_size()), (None, None));
        shape.interior_size_bounds()
    };
    assert_eq!(bounds(Combined::union(large, small)), [8.0, 9.0]);
    assert_eq!(bounds(Combined::intersection(large, small)), [0.0, 1.0]);
    assert_eq!(bounds(Combined::difference(large, small)), [7.0, 8.0]);
    assert_eq!(bounds(Combined::difference(small, large)), [0.0, 1.0]);
}

#[test]
fn an_empty_combination_is_refused() {
    let a = ball(1.0, 0.0);
    let block = cube(1.0, [0.0; 3]);
    let beside = cube(1.0, [1.0, 0.0, 0.0]);
    let inner = cube(0.5, [0.0; 3]);
    for empty in [
        Combined::difference(a, a),
        Combined::difference(inner, block),
        // They only touch, or are apart.
        Combined::intersection(block, beside),
        Combined::intersection(a, ball(1.0, 5.0)),
        // Rounding leaves a very thin layer.
        Combined::difference(cube(1.0 + 1e-15, [0.0; 3]), block),
        Combined::difference(cube(1.0 + 1e-9, [0.0; 3]), block),
        Combined::difference(Combined::union(a, block).unwrap(), ball(2.0, 0.0)),
    ] {
        assert_eq!(empty.unwrap_err(), ShapeError::NothingLeft);
    }
    let disk = Disk::new(1.0, [0.0; 2]).unwrap();
    let empty = Combined::difference(disk, disk);
    assert_eq!(empty.unwrap_err(), ShapeError::NothingLeft);
}

#[test]
fn a_part_without_an_interior_gives_its_reason() {
    let points = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let open = Mesh::new(&points, &[[0, 1, 2], [0, 1, 3]]).unwrap();
    let reason = open.check_interior().unwrap_err();
    assert_eq!(reason, ShapeError::OpenMesh([0, 2]));
    let a = ball(1.0, 0.0);
    for result in [
        Combined::union(open.clone(), a),
        Combined::union(a, open.clone()),
        Combined::intersection(a, open.clone()),
        Combined::difference(a, open),
    ] {
        assert_eq!(result.unwrap_err(), reason);
    }
    let triangle = Triangle3D::new([points[0], points[1], points[2]]).unwrap();
    for result in [
        Combined::difference(triangle, a),
        Combined::union(a, triangle),
    ] {
        assert_eq!(result.unwrap_err(), ShapeError::PartTooThin);
    }
    assert_eq!(Combined::union(a, a).unwrap().check_interior(), Ok(()));
}

#[test]
fn thin_parts_are_right_or_refused() {
    // A plate with a thickness of 1e-8, half of it on a block.
    let plate =
        |thickness: f64, x: f64, z: f64| Cuboid::new([1.0, 1.0, thickness], [x, 0.0, z]).unwrap();
    let block = cube(1.0, [0.0; 3]);
    let shape = Combined::union(block, plate(1e-8, 0.5, 0.5 + 0.5e-8)).unwrap();
    let surface = shape.sample_surface(100_000, 1);
    // The top of the plate, its free half, and the free half of the block.
    let is_top = |p: &&[f64; 3]| p[2] > 0.5 + 0.9e-8;
    let share = surface.iter().filter(is_top).count() as f64 / 100_000.0;
    assert!((share - 1.0 / 7.0).abs() < 0.004, "{share}");

    for thickness in [1e-11, 1e-14] {
        let result = Combined::union(block, plate(thickness, 1.0, 0.0));
        assert_eq!(result.unwrap_err(), ShapeError::PartTooThin);
    }
    // The step must be large for the far ball. It is too large for a tiny one.
    let far = Combined::union(ball(1e-3, 0.0), ball(1.0, 1e9));
    assert_eq!(far.unwrap_err(), ShapeError::PartTooThin);
    Combined::union(ball(1.0, 0.0), ball(1.0, 1e9)).unwrap();
}

/// The largest distance from 0 that a shape can have.
#[test]
fn shapes_far_from_zero_can_be_combined() {
    let away = 4e9;
    let at = |x: f64| cube(1.0, [away + x, away, 0.0]);
    let shape = Combined::union(at(0.0), at(1.0)).unwrap();
    let surface = shape.sample_surface(100_000, 1);
    let is_wall = |p: &&[f64; 3]| p[0] == away + 0.5 && p[1] != away - 0.5 && p[1] != away + 0.5;
    let wall = surface.iter().filter(is_wall).count();
    // Rounding puts some points of the long sides exactly there.
    assert!(wall < 20, "{wall} points on the wall");
}

#[test]
fn parts_with_very_different_sizes() {
    let a = ball(1.0, 0.0);
    // Half of a ball, with a much larger box.
    let half = Combined::intersection(a, cube(20.0, [10.0, 0.0, 0.0])).unwrap();
    assert!(half.sample_surface(1000, 1).iter().all(|p| p[0] >= 0.0));
    let result = Combined::intersection(a, cube(2000.0, [1000.0, 0.0, 0.0]));
    assert_eq!(result.unwrap_err(), ShapeError::SurfaceTooSmall);
    for size in [1e-120, 1e120] {
        let result = Combined::union(ball(size, 0.0), ball(size, size));
        assert_eq!(result.unwrap_err(), ShapeError::SizesOutOfRange);
    }
    for size in [1e-90, 1e90] {
        let shape = Combined::union(ball(size, 0.0), ball(size, size)).unwrap();
        assert!(shape
            .sample_surface(1000, 1)
            .iter()
            .all(|p| p[0] <= 2.0 * size));
    }
}

#[test]
fn many_parts_can_be_combined() {
    let mut row = Combined::union(ball(1.0, 0.0), ball(1.0, 1.0)).unwrap();
    for i in 2..1000 {
        row = Combined::union(row, ball(1.0, f64::from(i))).unwrap();
    }
    assert_eq!(row.bounds()[1], [1000.0, 1.0, 1.0]);
    assert!(row.contains([998.5, 0.0, 0.0]) && !row.contains([1000.5, 0.0, 0.0]));
    let mean = row
        .sample_interior(10_000, 1)
        .iter()
        .map(|p| p[0])
        .sum::<f64>()
        / 10_000.0;
    assert!((mean - 499.5).abs() < 12.0, "{mean}");

    // Each turn puts the old shape deeper.
    let disk = |x: f64| Disk::new(1.0, [x, 0.0]).unwrap();
    let mut shape = Combined::union(disk(0.0), disk(0.5)).unwrap();
    let error = (0..1000).find_map(|_| {
        let next = Combined::difference(shape.clone(), disk(1.5))
            .and_then(|cut| Combined::union(cut, disk(0.5)));
        match next {
            Ok(next) => {
                shape = next;
                None
            }
            Err(error) => Some(error),
        }
    });
    assert_eq!(error, Some(ShapeError::TooManyLevels));
    assert!(shape.contains([0.0, 0.0]));
    shape.sample_surface(100, 1);
}

#[test]
fn shapes_can_be_shared() {
    let shared: Arc<dyn Region<3>> = Arc::new(ball(1.0, 0.0));
    let tube = Arc::new(Cylinder::new(0.5, 4.0, [0.0; 3]).unwrap());
    let from_shared = Combined::difference(shared.clone(), tube.clone()).unwrap();
    let from_values = Combined::difference(ball(1.0, 0.0), *tube).unwrap();
    assert_eq!(
        from_shared.sample_surface(1000, 1),
        from_values.sample_surface(1000, 1)
    );
    // A shared combination still opens up.
    let whole = Arc::new(from_shared);
    let more = Combined::union(whole.clone(), Capsule::new(0.2, 1.0, [0.0; 3]).unwrap()).unwrap();
    assert!(more.contains([0.0; 3]) && !whole.contains([0.0; 3]));
    assert_eq!(
        shared.sample_interior(10, 1),
        ball(1.0, 0.0).sample_interior(10, 1)
    );
}

#[test]
fn flat_shapes_can_be_combined() {
    let square = Rectangle::new([2.0, 2.0], [0.0; 2]).unwrap();
    let hole = [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]];
    let shape = Combined::difference(square, Polygon::new(&hole).unwrap()).unwrap();
    assert!(!shape.contains([0.0; 2]) && shape.contains([0.8, 0.0]));
    // The outline is 8 long, and the hole is 4 long.
    let surface = shape.sample_surface(30_000, 1);
    let on_hole = surface
        .iter()
        .filter(|p| p[0].abs() < 0.9 && p[1].abs() < 0.9);
    let share = on_hole.count() as f64 / 30_000.0;
    assert!((share - 1.0 / 3.0).abs() < 0.01, "{share}");
}
