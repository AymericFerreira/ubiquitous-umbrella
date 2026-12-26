//! Checks what a shape knows about itself: which points it holds, the box
//! around it, its sizes and its normals.

use std::f64::consts::PI;

use ubiquitous_umbrella::{
    Capsule, Cone, Cuboid, Cylinder, Disk, Ellipsoid, Mesh, Polygon, Rectangle, Region, Shape,
    ShapeError, Sphere, Tetrahedron, Torus, Triangle, Triangle3D, Uniform,
};

const N: usize = 100_000;

const CENTER: [f64; 3] = [3.1, -7.3, 11.7];
const FLAT_CENTER: [f64; 2] = [3.1, -7.3];

/// A solid in the shape of an L, with a volume of 4 and an area of 18.
fn l_mesh() -> Mesh {
    let outline = [
        [0.0, 0.0],
        [3.0, 0.0],
        [3.0, 1.0],
        [1.0, 1.0],
        [1.0, 2.0],
        [0.0, 2.0],
    ];
    let points = [0.0, 1.0].map(|z| outline.map(|[x, y]| [x, y, z])).concat();
    let sides = (0..6).map(|i| vec![i, (i + 1) % 6, (i + 1) % 6 + 6, i + 6]);
    let ends = [(0..6).collect(), (6..12).collect()];
    let faces: Vec<Vec<usize>> = sides.chain(ends).collect();
    Mesh::new(&points, &faces).unwrap()
}

fn tetrahedron() -> [[f64; 3]; 4] {
    [
        [0.0, 0.0, 0.0],
        [3.0, 1.0, 0.5],
        [1.0, 3.0, 0.7],
        [1.0, 1.0, 2.9],
    ]
}

/// A ball made of triangles. No side is along an axis.
fn ball_mesh() -> Mesh {
    let mut points = vec![[0.0, 0.0, 1.0], [0.0, 0.0, -1.0]];
    let (rings, corners) = (12, 24);
    for i in 1..rings {
        let (ring, z) = (PI * f64::from(i) / f64::from(rings)).sin_cos();
        for j in 0..corners {
            let turn = 2.0 * PI * (f64::from(j) + 0.3) / f64::from(corners);
            points.push([ring * turn.cos(), ring * turn.sin(), z]);
        }
    }
    let at = |i: i32, j: i32| (2 + (i - 1) * corners + j.rem_euclid(corners)) as usize;
    let mut faces = Vec::new();
    for j in 0..corners {
        faces.push([0, at(1, j), at(1, j + 1)]);
        faces.push([1, at(rings - 1, j), at(rings - 1, j + 1)]);
        for i in 1..rings - 1 {
            faces.push([at(i, j), at(i + 1, j), at(i + 1, j + 1)]);
            faces.push([at(i, j), at(i + 1, j + 1), at(i, j + 1)]);
        }
    }
    Mesh::new(&points, &faces).unwrap()
}

fn flat_shapes() -> Vec<Box<dyn Region<2>>> {
    let arrow = [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [1.5, 2.0], [0.0, 4.0]];
    let hole = [[1.0, 1.0], [2.0, 1.0], [1.0, 1.5]];
    vec![
        Box::new(Disk::new(2.5, FLAT_CENTER).unwrap()),
        Box::new(Rectangle::new([2.5, 0.8], FLAT_CENTER).unwrap()),
        Box::new(Triangle::new([[0.1, 0.2], [1.1, 2.9], [3.3, 0.7]]).unwrap()),
        Box::new(Polygon::with_holes(&arrow, &[hole]).unwrap()),
    ]
}

fn solid_shapes() -> Vec<Box<dyn Region<3>>> {
    vec![
        Box::new(Sphere::new(2.5, CENTER).unwrap()),
        Box::new(Cuboid::new([2.5, 0.8, 1.9], CENTER).unwrap()),
        Box::new(Cylinder::new(2.5, 0.8, CENTER).unwrap()),
        Box::new(Cone::new(2.5, 0.8, CENTER).unwrap()),
        Box::new(Capsule::new(0.7, 1.8, CENTER).unwrap()),
        Box::new(Ellipsoid::new([2.5, 0.8, 1.3], CENTER).unwrap()),
        Box::new(Torus::new(2.5, 0.8, CENTER).unwrap()),
        Box::new(Tetrahedron::new(tetrahedron()).unwrap()),
        Box::new(Mesh::convex_hull(&tetrahedron()).unwrap()),
        Box::new(l_mesh()),
        Box::new(ball_mesh()),
    ]
}

/// Gives random points from another function, with the seeds of a shape.
struct From<F>(F);

impl<const D: usize, F: Fn(&mut Uniform) -> [f64; D] + Sync> Shape<D> for From<F> {
    fn interior_point(&self, random: &mut Uniform) -> [f64; D] {
        self.0(random)
    }

    fn surface_point(&self, random: &mut Uniform) -> [f64; D] {
        self.0(random)
    }
}

/// Returns points of the surface with their normals. A refused candidate gives
/// nothing.
fn normals<const D: usize>(shape: &dyn Region<D>, n: usize) -> Vec<([f64; D], [f64; D])> {
    let none = ([f64::NAN; D], [f64::NAN; D]);
    let points = From(|random: &mut Uniform| shape.surface_candidate(random).unwrap_or(none).0);
    let normals = From(|random: &mut Uniform| shape.surface_candidate(random).unwrap_or(none).1);
    let both = points.sample_surface(n, 1).into_iter();
    both.zip(normals.sample_surface(n, 1))
        .filter(|(p, _)| !p[0].is_nan())
        .collect()
}

fn moved<const D: usize>(p: [f64; D], normal: [f64; D], step: f64) -> [f64; D] {
    std::array::from_fn(|i| p[i] + step * normal[i])
}

/// Close to the boundary, rounding decides.
fn is_near_boundary<const D: usize>(shape: &dyn Region<D>, p: [f64; D]) -> bool {
    let mut answers = (0..2 * D).map(|i| {
        let step = if i % 2 == 0 { 1e-12 } else { -1e-12 };
        let mut near = p;
        near[i / 2] += step;
        shape.contains(near)
    });
    let first = answers.next().unwrap();
    answers.any(|answer| answer != first)
}

fn check_shape<const D: usize>(shape: &dyn Region<D>) {
    let [low, high] = shape.bounds();
    let is_in_box =
        |p: &[f64; D]| (0..D).all(|i| low[i] - 1e-12 <= p[i] && p[i] <= high[i] + 1e-12);

    // The points inside are inside.
    let points = shape.sample_interior(N, 1);
    assert!(points.iter().all(is_in_box), "{shape:?}");
    for p in &points {
        let is_right = shape.contains(*p) || is_near_boundary(shape, *p);
        assert!(is_right, "{shape:?}: {p:?} is not inside");
    }

    // The points of the surface have the inside on one side only. The two
    // sides are not tested very near to an edge.
    let surface = shape.sample_surface(N, 1);
    assert!(surface.iter().all(is_in_box), "{shape:?}");
    let candidates = normals(shape, N);
    let mut wrong = 0;
    for &(p, normal) in &candidates {
        let size: f64 = normal.iter().map(|v| v * v).sum();
        assert!((size - 1.0).abs() < 1e-12, "{shape:?}: normal {normal:?}");
        let sides = [1e-9, -1e-9].map(|step| shape.contains(moved(p, normal, step)));
        wrong += usize::from(sides[0] == sides[1]);
    }
    assert!(wrong <= 2, "{shape:?}: {wrong} normals are wrong");
    // The candidates give the points of the sampler, when none is refused.
    if candidates.len() == N {
        assert!(candidates.iter().map(|(p, _)| p).eq(&surface), "{shape:?}");
    }
    // The surface that the candidates cover and the exact size agree.
    let share = candidates.len() as f64 / N as f64;
    let expected = shape.surface_size().unwrap() / shape.surface_cover();
    let error = (expected * (1.0 - expected) / N as f64).sqrt();
    assert!(
        (share - expected).abs() <= 4.0 * error + 1e-12,
        "{shape:?}: {share}, not {expected}"
    );

    // Points in the box around the shape: the share inside gives the size.
    let box_size: f64 = (0..D).map(|i| high[i] - low[i]).product();
    let mut hits = 0;
    let mut touched = [[false; 2]; D];
    let units = From(|random: &mut Uniform| -> [f64; D] { std::array::from_fn(|_| random.unit()) });
    for unit in units.sample_interior(4 * N, 1) {
        let p = std::array::from_fn(|i| low[i] + unit[i] * (high[i] - low[i]));
        hits += usize::from(shape.contains(p));
    }
    for p in &surface {
        for i in 0..D {
            touched[i][0] |= p[i] - low[i] < 0.05 * (high[i] - low[i]);
            touched[i][1] |= high[i] - p[i] < 0.05 * (high[i] - low[i]);
        }
    }
    assert_eq!(touched, [[true; 2]; D], "{shape:?}: the box is too large");
    let share = hits as f64 / (4 * N) as f64;
    let [least, most] = shape.interior_size_bounds().map(|size| size / box_size);
    let error = 4.0 * (share * (1.0 - share) / (4 * N) as f64).sqrt() + 1e-12;
    assert!(
        least - error <= share && share <= most + error,
        "{shape:?}: {share} is not from {least} to {most}"
    );
    if shape.interior_size().is_some() {
        assert_eq!(least, most);
    }
}

#[test]
fn shapes_know_their_points_and_sizes() {
    for shape in flat_shapes() {
        check_shape(&*shape);
    }
    for shape in solid_shapes() {
        check_shape(&*shape);
    }
}

#[track_caller]
fn assert_close(value: Option<f64>, expected: f64) {
    let value = value.unwrap();
    let error = (value / expected - 1.0).abs();
    assert!(error < 1e-14, "{value}, not {expected}: error {error:e}");
}

#[test]
fn sizes_are_right() {
    let check2 = |shape: &dyn Region<2>, area, outline| {
        assert_close(shape.interior_size(), area);
        assert_close(shape.surface_size(), outline);
    };
    let check3 = |shape: &dyn Region<3>, volume, area| {
        assert_close(shape.interior_size(), volume);
        assert_close(shape.surface_size(), area);
    };
    check2(&Disk::new(2.0, [0.0; 2]).unwrap(), 4.0 * PI, 4.0 * PI);
    check2(&Rectangle::new([2.0, 3.0], [0.0; 2]).unwrap(), 6.0, 10.0);
    // The sides are 3, 4 and 5.
    let corners = [[1.0, 1.0], [1.0, 5.0], [4.0, 1.0]];
    check2(&Triangle::new(corners).unwrap(), 6.0, 12.0);
    let square = [[0.0, 0.0], [8.0, 0.0], [8.0, 8.0], [0.0, 8.0]];
    let polygon = Polygon::with_holes(&square, &[corners]).unwrap();
    check2(&polygon, 58.0, 44.0);

    check3(&Sphere::new(3.0, [0.0; 3]).unwrap(), 36.0 * PI, 36.0 * PI);
    check3(&Cuboid::new([2.0, 3.0, 4.0], [0.0; 3]).unwrap(), 24.0, 52.0);
    check3(
        &Cylinder::new(2.0, 3.0, [0.0; 3]).unwrap(),
        12.0 * PI,
        20.0 * PI,
    );
    // From the rim to the tip, the distance is 5.
    check3(
        &Cone::new(3.0, 4.0, [0.0; 3]).unwrap(),
        12.0 * PI,
        24.0 * PI,
    );
    check3(
        &Capsule::new(3.0, 2.0, [0.0; 3]).unwrap(),
        54.0 * PI,
        48.0 * PI,
    );
    check3(
        &Torus::new(3.0, 2.0, [0.0; 3]).unwrap(),
        24.0 * PI * PI,
        24.0 * PI * PI,
    );
    let corner = [[0.0; 3], [3.0, 0.0, 0.0], [0.0, 4.0, 0.0], [0.0, 0.0, 2.0]];
    // The last face has a normal of (8, 6, 12), and half of its length.
    let area = 6.0 + 3.0 + 4.0 + 244.0f64.sqrt() / 2.0;
    check3(&Tetrahedron::new(corner).unwrap(), 4.0, area);
    check3(&Mesh::convex_hull(&corner).unwrap(), 4.0, area);
    // Flat in 3D: an area and a length.
    let [a, b, c, _] = corner;
    check3(&Triangle3D::new([a, b, c]).unwrap(), 6.0, 12.0);

    let l_shape = l_mesh();
    // Boxes along the axes fill it exactly.
    assert_close(l_shape.interior_size(), 4.0);
    let [least, most] = l_shape.interior_size_bounds();
    assert!(least <= 4.0 + 1e-12 && 4.0 <= most + 1e-12);
    assert_close(l_shape.surface_size(), 18.0);
}

#[test]
fn ellipsoid_surfaces_are_right() {
    let area = |a: f64, b: f64, c: f64| Ellipsoid::new([a, b, c], [0.0; 3]).unwrap().surface_size();
    assert_close(area(3.0, 3.0, 3.0), 36.0 * PI);
    // With two equal radii, there are simple formulas.
    for (a, c) in [(1.0f64, 0.5f64), (1.0, 0.1), (2.0, 1.9), (1.0, 1e-3)] {
        let e = (1.0 - (c / a) * (c / a)).sqrt();
        let oblate =
            2.0 * PI * a * a + PI * c * c / e * ((1.0 + e) * (1.0 + e) / (c / a * c / a)).ln();
        let prolate = 2.0 * PI * c * c * (1.0 + a / (c * e) * e.asin());
        for (value, expected) in [
            (area(a, a, c), oblate),
            (area(a, c, a), oblate),
            (area(c, a, a), oblate),
            (area(c, c, a), prolate),
            (area(a, c, c), prolate),
        ] {
            let error = (value.unwrap() / expected - 1.0).abs();
            assert!(error < 2e-14, "{a}, {c}: {value:?}, not {expected}");
        }
    }
    // With three different radii, add up a fine grid. For a smooth function
    // that repeats, the middle rule is almost exact.
    let (a, b, c) = (3.0f64, 2.0f64, 1.0f64);
    let steps = 400;
    let mut sum = 0.0;
    for i in 0..steps {
        let (ring, z) = (PI * (f64::from(i) + 0.5) / f64::from(steps)).sin_cos();
        for j in 0..steps {
            let (y, x) = (2.0 * PI * f64::from(j) / f64::from(steps)).sin_cos();
            let [x, y, z] = [x * ring * b * c, y * ring * a * c, z * a * b];
            sum += (x * x + y * y + z * z).sqrt() * ring;
        }
    }
    let expected = sum * 2.0 * PI * PI / f64::from(steps * steps);
    let error = area(a, b, c).unwrap() / expected - 1.0;
    assert!(error.abs() < 1e-5, "{error:e}");
    // Almost flat, it is two disks. Almost a line, it is a thin prolate one.
    assert_close(area(1.0, 1.0, 1e-200), 2.0 * PI);
    assert_close(area(1.0, 1e-200, 1e-200), PI * PI * 1e-200);
}

#[test]
fn huge_tiny_and_thin_shapes_work() {
    let sphere = Sphere::new(1.5e308, [0.0; 3]).unwrap();
    assert!(sphere.contains([1e308, 1e308, 0.0]));
    assert!(!sphere.contains([1.2e308; 3]));
    assert_eq!(sphere.interior_size(), Some(f64::INFINITY));
    let torus = Torus::new(1e300, 1e-300, [0.0; 3]).unwrap();
    assert!(torus.contains([1e300, 0.0, 0.0]));
    assert!(!torus.contains([1e300, 0.0, 1.1e-300]));
    assert_close(torus.interior_size(), 2.0 * PI * PI * 1e-300);
    let cylinder = Cylinder::new(1e-200, 1e300, [0.0; 3]).unwrap();
    assert_close(cylinder.interior_size(), PI * 1e-100);
    for size in [1.7e308, 1e-300] {
        let triangle = Polygon::new(&[[-size, -size], [size, 0.0], [-size, size]]).unwrap();
        assert!(triangle.contains([0.0, 0.0]));
        assert!(!triangle.contains([size / 2.0, size / 2.0]));
        let vertices = [
            [-size, -size, -size],
            [size, size, -size],
            [size, -size, size],
            [-size, size, size],
        ];
        let tetrahedron = Tetrahedron::new(vertices).unwrap();
        let hull = Mesh::convex_hull(&vertices).unwrap();
        let faces = [[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]];
        let mesh = Mesh::new(&vertices, &faces).unwrap();
        for shape in [&tetrahedron as &dyn Region<3>, &hull, &mesh] {
            assert!(shape.contains([0.0; 3]));
            assert!(!shape.contains([0.9 * size; 3]));
            assert!(!shape.contains([f64::MAX; 3]));
        }
    }
}

#[test]
fn bad_points_are_outside() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::MAX] {
        for shape in flat_shapes() {
            for axis in 0..2 {
                let mut p = shape.sample_interior(1, 1)[0];
                p[axis] = value;
                assert!(!shape.contains(p), "{shape:?}: {p:?}");
            }
        }
        for shape in solid_shapes() {
            for axis in 0..3 {
                let mut p = shape.sample_interior(1, 1)[0];
                p[axis] = value;
                assert!(!shape.contains(p), "{shape:?}: {p:?}");
            }
        }
    }
}

#[test]
fn shapes_without_an_interior_hold_nothing() {
    let points = tetrahedron();
    let open = Mesh::new(&points, &[[0, 1, 2], [0, 1, 3]]).unwrap();
    assert_eq!(open.interior_size(), Some(0.0));
    assert_eq!(open.interior_size_bounds(), [0.0; 2]);
    assert!(open.surface_size().unwrap() > 0.0);
    // The last vertex of each face is a corner of the box.
    assert_eq!(open.bounds(), [[0.0; 3], [3.0, 3.0, 2.9]]);
    let triangle = Triangle3D::new([points[0], points[1], points[2]]).unwrap();
    assert_eq!(triangle.bounds(), [[0.0; 3], [3.0, 3.0, 0.7]]);
    for shape in [&open as &dyn Region<3>, &triangle] {
        assert!(!shape
            .sample_surface(1000, 1)
            .iter()
            .any(|p| shape.contains(*p)));
    }
    // The normals are in the plane of the triangle, away from its edges.
    for (p, normal) in normals(&triangle, 1000) {
        let [a, b, c] = triangle.vertices();
        let dot = |p: [f64; 3], q: [f64; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
        let minus = |p: [f64; 3], q: [f64; 3]| [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
        let edge = [[a, b], [b, c], [c, a]]
            .into_iter()
            .map(|[from, to]| minus(to, from))
            .map(|edge| dot(edge, normal).abs())
            .fold(f64::INFINITY, f64::min);
        assert!(edge < 1e-12, "{p:?}: {normal:?}");
    }
}

/// The answer for a mesh must be the same as with all its triangles. Many
/// lines through these points hit an edge or a corner.
#[test]
fn a_mesh_knows_the_points_on_its_grid() {
    let shape = l_mesh();
    for i in 0..32 {
        for j in 0..24 {
            for k in 0..12 {
                let [x, y, z] = [i, j, k].map(|v| f64::from(v) / 8.0 - 0.1875);
                let expected = z > 0.0
                    && z < 1.0
                    && x > 0.0
                    && y > 0.0
                    && (x < 3.0 && y < 1.0 || x < 1.0 && y < 2.0);
                assert_eq!(shape.contains([x, y, z]), expected, "{x}, {y}, {z}");
            }
        }
    }
    // The middle of the solid is on many lines and edges, seen along any axis.
    let ball = ball_mesh();
    assert!(ball.contains([0.0; 3]));
    assert!(!ball.contains([0.0, 0.0, 1.5]));
}

/// The parts of a mesh that overlap count as outside, like for its points.
#[test]
fn a_mesh_follows_its_own_rule_for_overlaps() {
    let corners = |low: f64, high: f64| {
        (0..8).map(move |i| [0, 1, 2].map(|k| if i >> k & 1 == 0 { low } else { high }))
    };
    let points: Vec<_> = corners(0.0, 2.0).chain(corners(1.0, 3.0)).collect();
    let cube = [
        [0, 2, 3, 1],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 4, 6, 2],
        [1, 3, 7, 5],
    ];
    let faces = [cube, cube.map(|face| face.map(|i| i + 8))].concat();
    let mesh = Mesh::new(&points, &faces).unwrap();
    for (place, expected) in [(0.5, true), (1.5, false), (2.5, true), (3.5, false)] {
        assert_eq!(mesh.contains([place, place, place]), expected, "{place}");
    }
    let [least, most] = mesh.interior_size_bounds();
    assert!(least <= 14.0 + 1e-12 && 14.0 <= most + 1e-12);
}

#[test]
fn shapes_too_far_from_zero_are_refused() {
    let far = |x: f64, width: f64| {
        let center = [0.0, x, 0.0];
        [
            Sphere::new(width / 2.0, center).err(),
            Cuboid::new([1e9, width, 1e9], center).err(),
            Cylinder::new(width / 2.0, 1e9, center).err(),
            Cylinder::new(1e9, width, [0.0, 0.0, x]).err(),
            Cone::new(width / 2.0, 1e9, center).err(),
            Cone::new(1e9, width, [0.0, 0.0, x]).err(),
            Capsule::new(width / 2.0, 1e9, center).err(),
            Capsule::new(width / 2.0, 1e9, [0.0, 0.0, x]).err(),
            Ellipsoid::new([1e9, width / 2.0, 1e9], center).err(),
            Torus::new(1e9, width / 2.0, center).err(),
            Disk::new(width / 2.0, [0.0, x]).err(),
            Rectangle::new([1e9, width], [0.0, x]).err(),
        ]
    };
    for width in [2.0, 1e-9, 1e-300] {
        assert_eq!(far(4e9 * width, width), [None; 12]);
        assert_eq!(far(-4e9 * width, width), [None; 12]);
        for x in [4.4e9 * width, -1e16 * width] {
            assert_eq!(far(x, width), [Some(ShapeError::TooFarFromZero); 12]);
        }
    }
    // At the limit, the points are still on the sphere within a millionth.
    let sphere = Sphere::new(1.0, [8e9; 3]).unwrap();
    for p in sphere.sample_surface(10_000, 1) {
        let square: f64 = p.iter().map(|v| (v - 8e9) * (v - 8e9)).sum();
        assert!((square.sqrt() - 1.0).abs() < 2e-6);
    }
}

/// Its two ways to make points give different points, to see which one is used.
#[derive(Debug)]
struct TwoWays;

impl Shape<2> for TwoWays {
    fn interior_point(&self, _: &mut Uniform) -> [f64; 2] {
        [1.0; 2]
    }

    fn surface_point(&self, _: &mut Uniform) -> [f64; 2] {
        [1.0; 2]
    }

    fn interior_points(&self, _: &mut Uniform, out: &mut [[f64; 2]]) {
        out.fill([2.0; 2]);
    }

    fn surface_points(&self, _: &mut Uniform, out: &mut [[f64; 2]]) {
        out.fill([3.0; 2]);
    }
}

#[test]
fn a_shared_shape_keeps_its_fast_way() {
    let shared = std::sync::Arc::new(TwoWays);
    assert_eq!(shared.sample_interior(3, 1), [[2.0; 2]; 3]);
    assert_eq!(shared.sample_surface(3, 1), [[3.0; 2]; 3]);
}
