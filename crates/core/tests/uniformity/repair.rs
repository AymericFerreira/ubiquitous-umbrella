//! Damaged meshes, and meshes with parts that overlap.

use ubiquitous_umbrella::{Cuboid, Mesh, MeshOptions, Shape};

use crate::{
    checks::{interiors, is_uniform, surfaces, N},
    mesh::{both, cross, cuboid_mesh, dot, minus, turn, turn_back, unit, unroll, Boxes},
    mesh::{Faces, Points},
};

/// A flat piece of the surface: one corner, and its two neighbors.
type Rectangles = Vec<[[f64; 3]; 3]>;

/// A rectangle at a right angle to an axis.
fn rectangle(axis: usize, place: f64, low: [f64; 2], high: [f64; 2]) -> [[f64; 3]; 3] {
    let point = |u: f64, v: f64| {
        let mut p = [place; 3];
        p[(axis + 1) % 3] = u;
        p[(axis + 2) % 3] = v;
        p
    };
    [
        point(low[0], low[1]),
        point(high[0], low[1]),
        point(low[0], high[1]),
    ]
}

fn sides_of_a_box(size: [f64; 3]) -> Rectangles {
    (0..6)
        .map(|i| {
            let axis = i / 2;
            let high = [size[(axis + 1) % 3], size[(axis + 2) % 3]];
            rectangle(axis, (i % 2) as f64 * size[axis], [0.0; 2], high)
        })
        .collect()
}

/// Checks a mesh along the axes, and the same mesh after a rotation.
fn check(
    (points, faces): (Points, Faces),
    options: &MeshOptions,
    boxes: Boxes,
    sides: &Rectangles,
) {
    let turned: Points = points.iter().map(|p| turn(*p)).collect();
    for (points, is_turned) in [(points, false), (turned, true)] {
        let back = |p: &[f64; 3]| if is_turned { turn_back(*p) } else { *p };
        let mesh = Mesh::with_options(&points, &faces, options).unwrap();
        for interior in interiors(&mesh, N) {
            let units: Vec<_> = interior.iter().map(|p| unit(&back(p), boxes)).collect();
            assert!(is_uniform(&units), "interior, turned: {is_turned}");
        }
        for surface in surfaces(&mesh, N) {
            let units: Vec<_> = surface.iter().map(|p| unroll(&back(p), sides)).collect();
            assert!(is_uniform(&units), "surface, turned: {is_turned}");
        }
    }
}

/// Points with coordinates from -1 to 1.
fn random_points(n: usize, seed: u64) -> Points {
    let cube = Cuboid::new([2.0; 3], [0.0; 3]).unwrap();
    cube.sample_interior(n, seed)
}

fn fill() -> MeshOptions {
    MeshOptions::new().fill_overlaps()
}

/// Each cube has 7 of its 8 units of volume alone, and they share 1.
const TWO_CUBES: Boxes = &[
    ([0.0, 0.0, 0.0], [2.0, 2.0, 2.0]),
    ([2.0, 1.0, 1.0], [3.0, 3.0, 3.0]),
    ([1.0, 2.0, 1.0], [2.0, 3.0, 3.0]),
    ([1.0, 1.0, 2.0], [2.0, 2.0, 3.0]),
];

#[test]
fn cubes_that_overlap_at_a_corner() {
    let sides = (0..3)
        .flat_map(|axis| {
            [
                rectangle(axis, 0.0, [0.0; 2], [2.0; 2]),
                rectangle(axis, 3.0, [1.0; 2], [3.0; 2]),
                // The rest of the face around the corner of the other cube.
                rectangle(axis, 2.0, [0.0, 0.0], [1.0, 2.0]),
                rectangle(axis, 2.0, [1.0, 0.0], [2.0, 1.0]),
                rectangle(axis, 1.0, [2.0, 1.0], [3.0, 3.0]),
                rectangle(axis, 1.0, [1.0, 2.0], [2.0, 3.0]),
            ]
        })
        .collect();
    let cubes = || {
        (
            cuboid_mesh([0.0; 3], [2.0; 3]),
            cuboid_mesh([1.0; 3], [3.0; 3]),
        )
    };
    let (first, second) = cubes();
    check(both(first, second), &fill(), TWO_CUBES, &sides);
    // The direction of one face, or of all of them, changes nothing.
    let (first, mut second) = cubes();
    second.1[3].reverse();
    check(both(first, second), &fill(), TWO_CUBES, &sides);
    let (mut first, mut second) = cubes();
    for face in first.1.iter_mut().chain(&mut second.1) {
        face.reverse();
    }
    check(both(first, second), &fill(), TWO_CUBES, &sides);
}

/// Four sides of the boxes are in the same planes.
#[test]
fn cubes_that_overlap_along_a_line() {
    let mesh = both(
        cuboid_mesh([0.0; 3], [1.0; 3]),
        cuboid_mesh([0.5, 0.0, 0.0], [1.5, 1.0, 1.0]),
    );
    let sides = sides_of_a_box([1.5, 1.0, 1.0]);
    check(mesh, &fill(), &[([0.0; 3], [1.5, 1.0, 1.0])], &sides);
}

#[test]
fn cubes_that_touch() {
    let mesh = both(
        cuboid_mesh([0.0; 3], [1.0; 3]),
        cuboid_mesh([1.0, 0.0, 0.0], [2.0, 1.0, 1.0]),
    );
    let sides = sides_of_a_box([2.0, 1.0, 1.0]);
    check(mesh, &fill(), &[([0.0; 3], [2.0, 1.0, 1.0])], &sides);

    // A small cube on a large one: a part of the large face is covered.
    let mesh = both(
        cuboid_mesh([0.0; 3], [1.0; 3]),
        cuboid_mesh([1.0, 0.2, 0.3], [1.5, 0.7, 0.8]),
    );
    let mut sides = sides_of_a_box([1.0; 3]);
    sides.remove(1);
    sides.extend([
        rectangle(0, 1.0, [0.0, 0.0], [0.2, 1.0]),
        rectangle(0, 1.0, [0.7, 0.0], [1.0, 1.0]),
        rectangle(0, 1.0, [0.2, 0.0], [0.7, 0.3]),
        rectangle(0, 1.0, [0.2, 0.8], [0.7, 1.0]),
        rectangle(0, 1.5, [0.2, 0.3], [0.7, 0.8]),
        rectangle(1, 0.2, [0.3, 1.0], [0.8, 1.5]),
        rectangle(1, 0.7, [0.3, 1.0], [0.8, 1.5]),
        rectangle(2, 0.3, [1.0, 0.2], [1.5, 0.7]),
        rectangle(2, 0.8, [1.0, 0.2], [1.5, 0.7]),
    ]);
    const BOXES: Boxes = &[([0.0; 3], [1.0; 3]), ([1.0, 0.2, 0.3], [1.5, 0.7, 0.8])];
    check(mesh, &fill(), BOXES, &sides);
}

/// Thin plates that cross each other are cut into pieces, with the same rule.
#[test]
fn thin_plates_that_cross() {
    const W: f64 = 1e-6;
    let mesh = both(
        cuboid_mesh([0.0; 3], [1.0, 1.0, W]),
        cuboid_mesh([0.4, 0.0, -0.5], [0.4 + W, 1.0, 0.5]),
    );
    const BOXES: Boxes = &[
        ([0.0; 3], [0.4, 1.0, W]),
        ([0.4 + W, 0.0, 0.0], [1.0, 1.0, W]),
        ([0.4, 0.0, -0.5], [0.4 + W, 1.0, 0.5]),
    ];
    let turned: Points = mesh.0.iter().map(|p| turn(*p)).collect();
    let solid = Mesh::with_options(&turned, &mesh.1, &fill()).unwrap();
    let points = solid.sample_interior(N, 1);
    let units: Vec<_> = points.iter().map(|p| unit(&turn_back(*p), BOXES)).collect();
    assert!(is_uniform(&units));
}

/// Each face has its own corners, and all of them are moved a little.
#[test]
fn cube_with_cracks() {
    let size = [2.0, 1.0, 1.5];
    let (corners, sides) = cuboid_mesh([0.0; 3], size);
    let mut moves = random_points(24, 1).into_iter();
    let mut points: Points = Vec::new();
    let mut faces: Faces = Vec::new();
    for side in sides {
        faces.push((points.len()..points.len() + 4).collect());
        for i in side {
            let away = moves.next().unwrap();
            points.push([0, 1, 2].map(|k| corners[i][k] + 1e-10 * away[k]));
        }
    }
    assert!(Mesh::new(&points, &faces)
        .unwrap()
        .check_interior()
        .is_err());
    let options = MeshOptions::new().join_corners(1e-9);
    check(
        (points, faces),
        &options,
        &[([0.0; 3], [2.0, 1.0, 1.5])],
        &sides_of_a_box(size),
    );
}

/// A missing side is flat here, so the guess is right.
#[test]
fn cube_with_a_missing_side() {
    let size = [2.0, 1.0, 1.5];
    let (points, mut faces) = cuboid_mesh([0.0; 3], size);
    faces.remove(4);
    let options = MeshOptions::new().close_holes();
    check(
        (points, faces),
        &options,
        &[([0.0; 3], [2.0, 1.0, 1.5])],
        &sides_of_a_box(size),
    );
}

/// A convex solid: its corners, and its faces that turn outward.
fn random_hull(seed: u64, is_on_grid: bool) -> (Points, Faces) {
    let mut points = random_points(10, seed);
    if is_on_grid {
        for v in points.iter_mut().flatten() {
            *v = (2.0 * *v).round() / 2.0;
        }
    }
    let hull = Mesh::convex_hull(&points).unwrap();
    let corners = hull.triangles().as_flattened().to_vec();
    let faces = (0..corners.len()).step_by(3).map(|i| vec![i, i + 1, i + 2]);
    (corners, faces.collect())
}

/// How far a point is outside of a convex solid. Inside, it is negative.
fn distance(p: [f64; 3], (points, faces): &(Points, Faces)) -> f64 {
    let middle = [0, 1, 2].map(|i| points.iter().map(|p| p[i]).sum::<f64>() / points.len() as f64);
    let distances = faces.iter().map(|face| {
        let [a, b, c] = [0, 1, 2].map(|i| points[face[i]]);
        let normal = cross(minus(b, a), minus(c, a));
        let away = |q| dot(normal, minus(q, a)) / dot(normal, normal).sqrt();
        away(p) * -away(middle).signum()
    });
    distances.fold(f64::NEG_INFINITY, f64::max)
}

/// Convex solids that cross in any way. The points must be the same share of
/// each solid as in a simple test: keep the points that no other solid covers.
#[test]
fn many_solids_that_cross() {
    for round in 0..40 {
        let is_on_grid = round % 2 == 0;
        let parts: Vec<_> = (0..4)
            .map(|i| random_hull(4 * round + i, is_on_grid))
            .collect();
        let mesh = parts.iter().cloned().reduce(both).unwrap();
        let mesh = Mesh::with_options(&mesh.0, &mesh.1, &fill()).unwrap();
        let points = mesh.sample_surface(20_000, 1);
        for p in &points {
            let nearest = parts.iter().map(|part| distance(*p, part));
            let nearest = nearest.fold(f64::INFINITY, f64::min);
            assert!(nearest.abs() < 1e-12, "round {round}: {p:?} is not outside");
        }
        for p in mesh.sample_interior(5_000, 1) {
            assert!(parts.iter().any(|part| distance(p, part) < 1e-12));
        }

        // The points of each solid alone. A point on two solids at once counts
        // for the first one.
        let mut areas = Vec::new();
        for (i, part) in parts.iter().enumerate() {
            let solid = Mesh::new(&part.0, &part.1).unwrap();
            let area = solid.triangles().iter().map(|[a, b, c]| {
                let normal = cross(minus(*b, *a), minus(*c, *a));
                dot(normal, normal).sqrt()
            });
            let samples = solid.sample_surface(20_000, 2);
            let is_free = |p: &&[f64; 3]| {
                parts.iter().enumerate().all(|(j, other)| {
                    let away = distance(**p, other);
                    i == j
                        || away > 1e-12
                        || (away > -1e-12 && touches_from_inside(**p, part, other) && i < j)
                })
            };
            let free = samples.iter().filter(is_free).count() as f64 / 20_000.0;
            areas.push(area.sum::<f64>() * free);
        }
        let total: f64 = areas.iter().sum();
        for (i, part) in parts.iter().enumerate() {
            let on_part = points.iter().filter(|p| {
                let first = parts
                    .iter()
                    .position(|part| distance(**p, part).abs() < 1e-12);
                first == Some(i)
            });
            let share = on_part.count() as f64 / 20_000.0;
            let expected = areas[i] / total;
            assert!(
                (share - expected).abs() < 0.02,
                "round {round}, part {i}: {share} and {expected}, {}",
                part.1.len()
            );
        }
    }
}

/// For a point on two solids: tells if both are on the same side of it. If
/// not, they only touch, and the point is inside.
fn touches_from_inside(p: [f64; 3], first: &(Points, Faces), second: &(Points, Faces)) -> bool {
    let middle =
        [0, 1, 2].map(|i| first.0.iter().map(|p| p[i]).sum::<f64>() / first.0.len() as f64);
    let step = [0, 1, 2].map(|i| p[i] + 1e-6 * (middle[i] - p[i]));
    distance(step, second) < 0.0
}
