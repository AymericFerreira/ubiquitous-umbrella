use std::f64::consts::TAU;

use ubiquitous_umbrella::{Mesh, Shape, Sphere};

use crate::{
    checks::{interiors, is_uniform, surfaces, unit_points, N},
    cuboid, tetrahedron,
};

pub type Points = Vec<[f64; 3]>;
pub type Faces = Vec<Vec<usize>>;

/// Boxes along the axes that do not overlap: their lowest and highest corners.
pub type Boxes = &'static [([f64; 3], [f64; 3])];

const L_SHAPE: Boxes = &[
    ([0.0, 0.0, 0.0], [3.0, 1.0, 0.7]),
    ([0.0, 1.0, 0.0], [1.0, 2.5, 0.7]),
];

const HOLE_THROUGH: Boxes = &[
    ([0.0, 0.0, 0.0], [3.0, 1.0, 1.5]),
    ([0.0, 1.0, 0.0], [1.0, 2.0, 1.5]),
    ([2.0, 1.0, 0.0], [3.0, 2.0, 1.5]),
    ([0.0, 2.0, 0.0], [3.0, 3.0, 1.5]),
];

const CAVITY: Boxes = &[
    ([0.0, 0.0, 0.0], [3.0, 3.0, 1.0]),
    ([0.0, 0.0, 1.0], [3.0, 1.0, 2.0]),
    ([0.0, 1.0, 1.0], [1.0, 2.0, 2.0]),
    ([2.0, 1.0, 1.0], [3.0, 2.0, 2.0]),
    ([0.0, 2.0, 1.0], [3.0, 3.0, 2.0]),
    ([0.0, 0.0, 2.0], [3.0, 3.0, 2.5]),
];

const PLATE: Boxes = &[([0.0, 0.0, 0.0], [2.0, 1.0, 1e-4])];

/// The faces of a cuboid, as vertex numbers. Bit 0 of a number is x, bit 1 is
/// y, bit 2 is z.
const SIDES: [[usize; 4]; 6] = [
    [0, 2, 3, 1],
    [4, 5, 7, 6],
    [0, 1, 5, 4],
    [2, 6, 7, 3],
    [0, 4, 6, 2],
    [1, 3, 7, 5],
];

fn corners(low: [f64; 3], high: [f64; 3]) -> Points {
    (0..8)
        .map(|i| [0, 1, 2].map(|k| if i >> k & 1 == 0 { low[k] } else { high[k] }))
        .collect()
}

pub fn cuboid_mesh(low: [f64; 3], high: [f64; 3]) -> (Points, Faces) {
    (corners(low, high), SIDES.map(|s| s.to_vec()).to_vec())
}

/// Puts two meshes in one.
pub fn both((mut points, mut faces): (Points, Faces), other: (Points, Faces)) -> (Points, Faces) {
    let shift = |face: &Vec<usize>| face.iter().map(|i| i + points.len()).collect();
    faces.extend(other.1.iter().map(shift).collect::<Vec<_>>());
    points.extend(other.0);
    (points, faces)
}

/// A flat outline with 6 corners, lifted to a solid.
fn l_mesh() -> (Points, Faces) {
    let outline = [
        [0.0, 0.0],
        [3.0, 0.0],
        [3.0, 1.0],
        [1.0, 1.0],
        [1.0, 2.5],
        [0.0, 2.5],
    ];
    let level = |z: f64| outline.map(|[x, y]| [x, y, z]);
    let mut faces: Faces = (0..6)
        .map(|i| vec![i, (i + 1) % 6, (i + 1) % 6 + 6, i + 6])
        .collect();
    faces.push((0..6).rev().collect());
    faces.push((6..12).collect());
    ([level(0.0), level(0.7)].concat(), faces)
}

fn hole_mesh() -> (Points, Faces) {
    let square = |low: f64, high: f64, z| {
        [[low, low], [high, low], [high, high], [low, high]].map(|[x, y]| [x, y, z])
    };
    let points = [
        square(0.0, 3.0, 0.0),
        square(1.0, 2.0, 0.0),
        square(0.0, 3.0, 1.5),
        square(1.0, 2.0, 1.5),
    ]
    .concat();
    let faces = (0..4)
        .flat_map(|i| {
            let j = (i + 1) % 4;
            [
                vec![i, i + 8, j + 8, j],
                vec![i + 4, j + 4, j + 12, i + 12],
                vec![i, j, j + 4, i + 4],
                vec![i + 8, i + 12, j + 12, j + 8],
            ]
        })
        .collect();
    (points, faces)
}

fn cavity_mesh() -> (Points, Faces) {
    both(
        cuboid_mesh([0.0; 3], [3.0, 3.0, 2.5]),
        cuboid_mesh([1.0; 3], [2.0; 3]),
    )
}

/// (volume in the boxes before the point, position across the box in y and z)
pub fn unit(p: &[f64; 3], boxes: Boxes) -> [f64; 3] {
    let volume =
        |(low, high): &([f64; 3], [f64; 3])| -> f64 { (0..3).map(|i| high[i] - low[i]).product() };
    let mut before = 0.0;
    let mut place = None;
    for one in boxes {
        let (low, high) = one;
        if (0..3).all(|i| low[i] - 1e-9 <= p[i] && p[i] <= high[i] + 1e-9) {
            let [x, y, z] = [0, 1, 2].map(|i| (p[i] - low[i]) / (high[i] - low[i]));
            place = Some((before + volume(one) * x, y, z));
        }
        before += volume(one);
    }
    let (along, y, z) = place.unwrap_or_else(|| panic!("{p:?} is outside"));
    [along / before, y, z]
}

/// Puts all the faces of the mesh side by side in the unit square, without
/// using the triangles of the mesh.
pub fn unroll(p: &[f64; 3], rectangles: &[[[f64; 3]; 3]]) -> [f64; 2] {
    let mut before = 0.0;
    let mut place = None;
    for [corner, first, second] in rectangles {
        let [u, v, to_point] = [
            minus(*first, *corner),
            minus(*second, *corner),
            minus(*p, *corner),
        ];
        let area = (dot(u, u) * dot(v, v)).sqrt();
        let (s, t) = (dot(to_point, u) / dot(u, u), dot(to_point, v) / dot(v, v));
        let away = [0, 1, 2].map(|i| to_point[i] - s * u[i] - t * v[i]);
        let is_in = |share: f64| (-1e-9..1.0 + 1e-9).contains(&share);
        if dot(away, away).sqrt() < 1e-9 && is_in(s) && is_in(t) {
            place = Some((before + area * s, t));
        }
        before += area;
    }
    let (along, across) = place.unwrap_or_else(|| panic!("{p:?} is not on a face"));
    [along / before, across]
}

pub fn minus(p: [f64; 3], q: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| p[i] - q[i])
}

pub fn dot(p: [f64; 3], q: [f64; 3]) -> f64 {
    p[0] * q[0] + p[1] * q[1] + p[2] * q[2]
}

pub fn cross(p: [f64; 3], q: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        p[j] * q[k] - p[k] * q[j]
    })
}

/// The rows of a rotation matrix. No axis stays in place.
fn rotation() -> [[f64; 3]; 3] {
    let (s, c) = 0.7f64.sin_cos();
    let (t, d) = 1.1f64.sin_cos();
    [[c, -s, 0.0], [d * s, d * c, -t], [t * s, t * c, d]]
}

pub fn turn(p: [f64; 3]) -> [f64; 3] {
    rotation().map(|row| dot(row, p))
}

pub fn turn_back(p: [f64; 3]) -> [f64; 3] {
    let [a, b, c] = rotation();
    [0, 1, 2].map(|i| a[i] * p[0] + b[i] * p[1] + c[i] * p[2])
}

/// Cuts the surface into rectangles: one corner of each, and its two neighbors.
/// The lowest and highest faces can have any shape. So they come from the
/// boxes, and not from the mesh.
fn rectangles((points, faces): &(Points, Faces), boxes: Boxes) -> Vec<[[f64; 3]; 3]> {
    let heights = || points.iter().map(|p| p[2]);
    let ends = [
        heights().fold(f64::INFINITY, f64::min),
        heights().fold(f64::NEG_INFINITY, f64::max),
    ];
    let is_end = |face: &&Vec<usize>| {
        ends.iter()
            .any(|z| face.iter().all(|i| points[*i][2] == *z))
    };
    let sides = faces.iter().filter(|face| !is_end(face)).map(|face| {
        assert_eq!(face.len(), 4);
        [face[0], face[1], face[3]].map(|i| points[i])
    });
    let ends = ends.iter().flat_map(|&z| {
        let reaches = move |(low, high): &&([f64; 3], [f64; 3])| low[2] == z || high[2] == z;
        boxes.iter().filter(reaches).map(move |(low, high)| {
            [
                [low[0], low[1], z],
                [high[0], low[1], z],
                [low[0], high[1], z],
            ]
        })
    });
    sides.chain(ends).collect()
}

/// Checks a mesh along the axes, and the same mesh after a rotation.
fn check(mesh: (Points, Faces), boxes: Boxes) {
    let rectangles = rectangles(&mesh, boxes);
    let (points, faces) = mesh;
    let turned: Points = points.iter().map(|p| turn(*p)).collect();
    for (points, is_turned) in [(points, false), (turned, true)] {
        let back = |p: [f64; 3]| if is_turned { turn_back(p) } else { p };
        let mesh = Mesh::new(&points, &faces).unwrap();
        for interior in interiors(&mesh, N) {
            let units: Vec<_> = interior.iter().map(|p| unit(&back(*p), boxes)).collect();
            assert!(is_uniform(&units));
        }
        for surface in surfaces(&mesh, N) {
            let units: Vec<_> = surface
                .iter()
                .map(|p| unroll(&back(*p), &rectangles))
                .collect();
            assert!(is_uniform(&units));
        }
    }
}

#[test]
fn solid_in_the_shape_of_an_l() {
    check(l_mesh(), L_SHAPE);
}

#[test]
fn box_with_a_hole_through_it() {
    check(hole_mesh(), HOLE_THROUGH);
}

#[test]
fn box_with_a_cavity() {
    check(cavity_mesh(), CAVITY);
}

#[test]
fn thin_plate() {
    check(cuboid_mesh([0.0; 3], [2.0, 1.0, 1e-4]), PLATE);
}

/// The same checks as for the `Cuboid` shape.
#[test]
fn a_cuboid_mesh_is_like_a_cuboid() {
    let half = cuboid::SIZE.map(|s| s / 2.0);
    let [low, high] = [-1.0, 1.0].map(|side| [0, 1, 2].map(|i| cuboid::CENTER[i] + side * half[i]));
    let (points, faces) = cuboid_mesh(low, high);
    for mesh in [
        Mesh::new(&points, &faces).unwrap(),
        Mesh::convex_hull(&points).unwrap(),
    ] {
        for interior in interiors(&mesh, N) {
            assert!(is_uniform(
                &interior.iter().map(cuboid::unit).collect::<Vec<_>>()
            ));
        }
        for surface in surfaces(&mesh, N) {
            assert!(is_uniform(
                &surface.iter().map(cuboid::unroll).collect::<Vec<_>>()
            ));
        }
    }
}

/// The same checks as for the `Tetrahedron` shape.
#[test]
fn a_tetrahedron_mesh_is_like_a_tetrahedron() {
    let faces = [[1, 2, 3], [0, 2, 3], [0, 1, 3], [0, 1, 2]];
    for mesh in [
        Mesh::new(&tetrahedron::VERTICES, &faces).unwrap(),
        Mesh::convex_hull(&tetrahedron::VERTICES).unwrap(),
    ] {
        for interior in interiors(&mesh, N) {
            assert!(is_uniform(
                &interior.iter().map(tetrahedron::unit).collect::<Vec<_>>()
            ));
        }
        for surface in surfaces(&mesh, N) {
            assert!(is_uniform(
                &surface.iter().map(tetrahedron::unroll).collect::<Vec<_>>()
            ));
        }
    }
}

/// Points inside, on faces and on edges change nothing.
#[test]
fn a_hull_ignores_points_that_are_not_corners() {
    let mut points = corners([0.0; 3], [2.0, 1.0, 1e-4]);
    for i in 0..27 {
        let place = [i % 3, i / 3 % 3, i / 9].map(|v| f64::from(v) / 2.0);
        points.push([place[0] * 2.0, place[1], place[2] * 1e-4]);
    }
    points.rotate_left(20);
    for interior in interiors(&Mesh::convex_hull(&points).unwrap(), N) {
        let units: Vec<_> = interior.iter().map(|p| unit(p, PLATE)).collect();
        assert!(is_uniform(&units));
    }
}

/// A tube bent into a ring, with 2 triangles for each of its `n * m` parts.
fn torus(n: usize, m: usize) -> (Points, Faces) {
    let points = (0..n * m)
        .map(|k| {
            let along = TAU * (k / m) as f64 / n as f64;
            let around = TAU * (k % m) as f64 / m as f64;
            let r = 2.0 + 0.8 * around.cos();
            [r * along.cos(), r * along.sin(), 0.8 * around.sin()]
        })
        .collect();
    let faces = (0..n * m)
        .flat_map(|k| {
            let at = |i: usize, j: usize| (k / m + i) % n * m + (k % m + j) % m;
            let [a, b, c, d] = [at(0, 0), at(1, 0), at(1, 1), at(0, 1)];
            [vec![a, b, c], vec![a, c, d]]
        })
        .collect();
    (points, faces)
}

/// The exact volume of a mesh, and the exact means of x, y, z, x², y², z² and
/// xy in it. It adds tetrahedra from the origin to each triangle. Those
/// outside cancel out.
pub fn moments(triangles: &[[[f64; 3]; 3]]) -> (f64, [f64; 7]) {
    let mut volume = 0.0;
    let mut sums = [0.0; 7];
    for [a, b, c] in triangles {
        let part = dot(*a, cross(*b, *c)) / 6.0;
        volume += part;
        // The mean of a product in a tetrahedron with one corner at 0.
        let product = |i: usize, j: usize| {
            let own: f64 = [a, b, c].iter().map(|p| p[i] * p[j]).sum();
            let all = |i: usize| a[i] + b[i] + c[i];
            (own + all(i) * all(j)) / 20.0
        };
        for i in 0..3 {
            sums[i] += part * (a[i] + b[i] + c[i]) / 4.0;
            sums[3 + i] += part * product(i, i);
        }
        sums[6] += part * product(0, 1);
    }
    (volume.abs(), sums.map(|s| s / volume))
}

/// Compares the means over many points with the exact ones. It also compares
/// the share of the points in a small box, which must be inside the solid. This
/// one depends on the volume.
fn has_right_moments(points: &[[f64; 3]], mesh: &Mesh, inner: [[f64; 3]; 2]) -> bool {
    let (volume, expected) = moments(mesh.triangles());
    let [low, high] = inner;
    let share = (0..3).map(|i| high[i] - low[i]).product::<f64>() / volume;
    let is_in = |p: &[f64; 3]| (0..3).all(|i| low[i] <= p[i] && p[i] < high[i]);
    let values = |p: &[f64; 3]| {
        let [x, y, z] = *p;
        let in_box = f64::from(u8::from(is_in(p)));
        [x, y, z, x * x, y * y, z * z, x * y, in_box]
    };
    let n = points.len() as f64;
    let mut means = [0.0; 8];
    let mut squares = [0.0; 8];
    for p in points {
        for (i, v) in values(p).into_iter().enumerate() {
            means[i] += v / n;
            squares[i] += v * v / n;
        }
    }
    (0..8).all(|i| {
        let expected = if i < 7 { expected[i] } else { share };
        let deviation = ((squares[i] - means[i] * means[i]) / n).sqrt();
        (means[i] - expected).abs() < 4.0 * deviation
    })
}

const IN_TORUS: [[f64; 3]; 2] = [[1.6, -0.6, -0.4], [2.3, 0.6, 0.4]];

#[test]
fn fine_torus() {
    let (points, faces) = torus(120, 50);
    assert_eq!(faces.len(), 12_000);
    let mesh = Mesh::new(&points, &faces).unwrap();
    let volume = moments(mesh.triangles()).0;
    let round = TAU / 2.0 * 0.8 * 0.8 * TAU * 2.0;
    assert!((volume / round - 1.0).abs() < 0.01, "{volume}, {round}");
    for interior in interiors(&mesh, 1_000_000) {
        assert!(has_right_moments(&interior, &mesh, IN_TORUS));
    }
}

#[test]
fn hull_of_thousands_of_points_on_a_sphere() {
    let points = Sphere::new(1.0, [0.5, -0.2, 0.1])
        .unwrap()
        .sample_surface(5000, 1);
    let mesh = Mesh::convex_hull(&points).unwrap();
    assert_eq!(mesh.vertices(), points);
    // Euler's formula for a closed solid.
    assert_eq!(mesh.triangles().len(), 2 * points.len() - 4);
    let volume = moments(mesh.triangles()).0;
    let round = 2.0 / 3.0 * TAU;
    assert!((volume / round - 1.0).abs() < 0.01, "{volume}, {round}");
    let inner = [[0.2, -0.5, -0.3], [0.9, 0.3, 0.5]];
    for interior in interiors(&mesh, 1_000_000) {
        assert!(has_right_moments(&interior, &mesh, inner));
    }

    // The same solid, without the fast way for convex solids.
    let corners = mesh.triangles().as_flattened();
    let faces: Vec<_> = (0..corners.len())
        .step_by(3)
        .map(|i| [i, i + 1, i + 2])
        .collect();
    let slow = Mesh::new(corners, &faces).unwrap();
    for interior in interiors(&slow, 1_000_000) {
        assert!(has_right_moments(&interior, &mesh, inner));
    }
}

/// The documented rule: the space that two parts share is outside.
#[test]
fn the_common_space_of_two_parts_is_outside() {
    let (points, faces) = both(
        cuboid_mesh([0.0; 3], [2.0; 3]),
        cuboid_mesh([1.0; 3], [3.0; 3]),
    );
    let points = Mesh::new(&points, &faces).unwrap().sample_interior(N, 1);
    let is_in = |p: &[f64; 3], low: f64| p.iter().all(|v| (low..=low + 2.0).contains(v));
    assert!(points.iter().all(|p| is_in(p, 0.0) != is_in(p, 1.0)));
    let first = points.iter().filter(|p| is_in(p, 0.0)).count() as f64;
    assert!((first / N as f64 - 0.5).abs() < 0.005);
}

/// Wrong: the largest parts get as many points as the others.
#[test]
fn checks_reject_same_number_of_points_in_each_box() {
    let units: Vec<_> = unit_points()
        .iter()
        .zip(unit_points().iter().rev())
        .map(|([part, a, b], [c, _, _])| {
            let (low, high) = CAVITY[(part * 6.0).min(5.0) as usize];
            let shares = [a, b, c];
            unit(
                &[0, 1, 2].map(|i| low[i] + shares[i] * (high[i] - low[i])),
                CAVITY,
            )
        })
        .collect();
    assert!(!is_uniform(&units));
}

fn point_in_triangle([a, b, c]: [[f64; 3]; 3], s: f64, t: f64) -> [f64; 3] {
    let (s, t) = if s + t > 1.0 {
        (1.0 - s, 1.0 - t)
    } else {
        (s, t)
    };
    [0, 1, 2].map(|i| a[i] + s * (b[i] - a[i]) + t * (c[i] - a[i]))
}

/// Wrong: small triangles get as many points as large ones.
#[test]
fn checks_reject_same_number_of_points_on_each_triangle() {
    let solid = hole_mesh();
    let mesh = Mesh::new(&solid.0, &solid.1).unwrap();
    let rectangles = rectangles(&solid, HOLE_THROUGH);
    let units: Vec<_> = unit_points()
        .iter()
        .map(|[pick, s, t]| {
            let triangles = mesh.triangles();
            let pick = (pick * triangles.len() as f64) as usize;
            let triangle = triangles[pick.min(triangles.len() - 1)];
            unroll(&point_in_triangle(triangle, *s, *t), &rectangles)
        })
        .collect();
    assert!(!is_uniform(&units));
}

/// Wrong for a solid with a hole: tetrahedra from the center to each
/// triangle, picked by volume. The moments must see it.
#[test]
fn checks_reject_tetrahedra_from_the_center_of_a_torus() {
    let (points, faces) = torus(120, 50);
    let mesh = Mesh::new(&points, &faces).unwrap();
    let mut total = 0.0;
    let limits: Vec<_> = mesh
        .triangles()
        .iter()
        .map(|[a, b, c]| {
            total += dot(*a, cross(*b, *c)).abs();
            total
        })
        .collect();
    let wrong: Points = unit_points()
        .iter()
        .zip(unit_points().iter().rev())
        .map(|([pick, s, t], [u, _, _])| {
            let i = limits.partition_point(|limit| *limit < pick * total);
            let on_face = point_in_triangle(mesh.triangles()[i], *s, *t);
            on_face.map(|v| v * u.cbrt())
        })
        .collect();
    assert!(!has_right_moments(&wrong, &mesh, IN_TORUS));
}
