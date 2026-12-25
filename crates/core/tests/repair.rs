//! What the options for damaged meshes accept, and what they refuse.

use ubiquitous_umbrella::{Mesh, MeshOptions, Shape, ShapeError, Sphere};

type Points = Vec<[f64; 3]>;
type Faces = Vec<Vec<usize>>;

/// The faces of a cube, as numbers of its 8 corners. All point outward.
const FACES: [[usize; 4]; 6] = [
    [0, 2, 3, 1],
    [4, 5, 7, 6],
    [0, 1, 5, 4],
    [2, 6, 7, 3],
    [0, 4, 6, 2],
    [1, 3, 7, 5],
];

fn cube(low: f64, high: f64) -> (Points, Faces) {
    let corner = |i: usize| [0, 1, 2].map(|k| if i >> k & 1 == 0 { low } else { high });
    (
        (0..8).map(corner).collect(),
        FACES.map(|f| f.to_vec()).to_vec(),
    )
}

fn both((mut points, mut faces): (Points, Faces), other: (Points, Faces)) -> (Points, Faces) {
    let shift = |face: &Vec<usize>| face.iter().map(|i| i + points.len()).collect();
    faces.extend(other.1.iter().map(shift).collect::<Vec<_>>());
    points.extend(other.0);
    (points, faces)
}

fn inward((points, mut faces): (Points, Faces)) -> (Points, Faces) {
    faces.iter_mut().for_each(|face| face.reverse());
    (points, faces)
}

fn build(mesh: &(Points, Faces), options: MeshOptions) -> Result<Mesh, ShapeError> {
    Mesh::with_options(&mesh.0, &mesh.1, &options)
}

fn join(distance: f64) -> MeshOptions {
    MeshOptions::new().join_corners(distance)
}

fn fill() -> MeshOptions {
    MeshOptions::new().fill_overlaps()
}

/// The share of the points of the interior in a cube.
fn share_in(mesh: &Mesh, low: f64, high: f64) -> f64 {
    let points = mesh.sample_interior(100_000, 7);
    let is_in = |p: &&[f64; 3]| p.iter().all(|v| (low..=high).contains(v));
    points.iter().filter(is_in).count() as f64 / 100_000.0
}

#[test]
fn without_options_nothing_changes() {
    let mesh = both(cube(0.0, 2.0), cube(1.0, 3.0));
    let same = build(&mesh, MeshOptions::new()).unwrap();
    let new = Mesh::new(&mesh.0, &mesh.1).unwrap();
    assert_eq!(same, new);
    // A good mesh has nothing to join and no hole to close.
    let repaired = build(&mesh, join(1e-3).close_holes()).unwrap();
    assert_eq!(repaired, new);
}

#[test]
fn distances_to_join_must_make_sense() {
    for distance in [0.0, -1.0, f64::NAN, f64::INFINITY, 1.0, 5.0] {
        assert_eq!(
            build(&cube(0.0, 1.0), join(distance)),
            Err(ShapeError::InvalidJoinDistance),
            "{distance}"
        );
    }
}

/// One corner of one face is at another place.
fn cracked(distance: f64) -> (Points, Faces) {
    let (mut points, mut faces) = cube(0.0, 1.0);
    points.push([1.0, 1.0, 1.0 + distance]);
    faces[1][2] = 8;
    (points, faces)
}

#[test]
fn cracks_close_only_when_asked() {
    let mesh = cracked(1e-7);
    let open = Mesh::new(&mesh.0, &mesh.1).unwrap();
    assert_eq!(open.check_interior(), Err(ShapeError::OpenMesh([5, 7])));
    let still_open = build(&mesh, join(1e-8)).unwrap();
    assert_eq!(
        still_open.check_interior(),
        Err(ShapeError::OpenMesh([5, 7]))
    );
    let closed = build(&mesh, join(1e-6)).unwrap();
    closed.check_interior().unwrap();
    // The place of the lowest number is kept.
    assert!(closed
        .triangles()
        .as_flattened()
        .iter()
        .all(|p| p[2] <= 1.0));
    // A face with 4 corners is not flat with this corner, but only by as much
    // as the distance.
    build(&cracked(1e-3), join(1e-2))
        .unwrap()
        .check_interior()
        .unwrap();
    let message = open.check_interior().unwrap_err().to_string();
    assert!(message.contains("join the corners"), "{message}");
}

#[test]
fn long_chains_of_close_corners_are_refused() {
    let (mut points, mut faces) = cube(0.0, 1.0);
    // Three copies of corner 7, in a row.
    points.extend([[1.0, 1.0, 1.001], [1.0, 1.0, 1.002]]);
    faces[1][2] = 8;
    faces[3][2] = 9;
    let mesh = (points, faces);
    assert_eq!(
        build(&mesh, join(0.0015)),
        Err(ShapeError::LongChain([7, 9]))
    );
    build(&mesh, join(0.0025))
        .unwrap()
        .check_interior()
        .unwrap();
    // The order of the vertices changes nothing.
    let (mut points, mut faces) = mesh;
    points.swap(7, 8);
    for i in faces.iter_mut().flatten() {
        *i = [0, 1, 2, 3, 4, 5, 6, 8, 7, 9][*i];
    }
    let mesh = (points, faces);
    assert_eq!(
        build(&mesh, join(0.0015)),
        Err(ShapeError::LongChain([8, 9]))
    );
    build(&mesh, join(0.0025))
        .unwrap()
        .check_interior()
        .unwrap();
}

#[test]
fn triangles_can_collapse_when_corners_are_joined() {
    // A corner of the cube is cut by a tiny triangle.
    let (mut points, _) = cube(0.0, 1.0);
    let small = 1e-6;
    points[7] = [1.0 - small, 1.0, 1.0];
    points.extend([[1.0, 1.0 - small, 1.0], [1.0, 1.0, 1.0 - small]]);
    let faces: Faces = vec![
        vec![0, 2, 3, 1],
        vec![0, 1, 5, 4],
        vec![0, 4, 6, 2],
        vec![4, 5, 8, 7, 6],
        vec![2, 6, 7, 9, 3],
        vec![1, 3, 9, 8, 5],
        vec![7, 8, 9],
    ];
    let mesh = (points, faces);
    let exact = Mesh::new(&mesh.0, &mesh.1).unwrap();
    exact.check_interior().unwrap();
    let joined = build(&mesh, join(1e-5)).unwrap();
    joined.check_interior().unwrap();
    assert_eq!(joined.triangles().len(), 12);
    assert_eq!(exact.triangles().len(), 16);
}

#[test]
fn a_plate_thinner_than_the_distance_is_refused() {
    let (mut points, faces) = cube(0.0, 1.0);
    points.iter_mut().for_each(|p| p[2] *= 1e-4);
    let plate = (points, faces);
    assert_eq!(build(&plate, join(1e-3)), Err(ShapeError::JoinedFaces(1)));
    // A face that is there twice has its own error.
    let (points, mut faces) = cube(0.0, 1.0);
    faces.push(vec![1, 3, 2, 0]);
    let mesh = (points, faces);
    assert_eq!(build(&mesh, join(1e-3)), Err(ShapeError::RepeatedFace(6)));
}

/// One side is cut in three, but its neighbors do not know the new corners.
fn side_in_parts(away: f64) -> (Points, Faces) {
    let (mut points, mut faces) = cube(0.0, 1.0);
    points.extend([
        [1.0, 0.3, away],
        [1.0, 0.3, 1.0],
        [1.0, 0.6, 0.0],
        [1.0, 0.6, 1.0 - away],
    ]);
    faces.pop();
    faces.extend([vec![1, 8, 9, 5], vec![8, 10, 11, 9], vec![10, 3, 7, 11]]);
    (points, faces)
}

#[test]
fn corners_on_the_edge_of_a_neighbor_are_joined_to_it() {
    for away in [0.0, 1e-5] {
        let mesh = side_in_parts(away);
        assert!(build(&mesh, MeshOptions::new())
            .unwrap()
            .check_interior()
            .is_err());
        for options in [join(1e-4), join(1e-4).fill_overlaps()] {
            let closed = build(&mesh, options).unwrap();
            closed.check_interior().unwrap();
            assert!((share_in(&closed, 0.0, 0.5) - 0.125).abs() < 0.005);
        }
    }
    let far = build(&side_in_parts(1e-3), join(1e-4)).unwrap();
    assert!(far.check_interior().is_err());
}

#[test]
fn holes_close_only_when_asked() {
    // Two sides that touch are missing: this is one hole around a corner.
    let (points, mut faces) = cube(0.0, 1.0);
    faces.truncate(4);
    faces.push(FACES[5].to_vec());
    faces.remove(1);
    let mesh = (points, faces);
    let open = Mesh::new(&mesh.0, &mesh.1).unwrap();
    assert!(open.check_interior().is_err());
    let closed = build(&mesh, MeshOptions::new().close_holes()).unwrap();
    closed.check_interior().unwrap();
    // The lid uses only the corners of the hole.
    assert_eq!(closed.triangles().len(), open.triangles().len() + 4);

    // Two holes that touch at a corner.
    let (points, mut faces) = cube(0.0, 1.0);
    let bottom = faces.remove(0);
    let halves = |f: &[usize]| [vec![f[0], f[1], f[2]], vec![f[0], f[2], f[3]]];
    let top = halves(&faces.remove(0));
    faces.extend(halves(&bottom).into_iter().take(1));
    faces.extend(top.into_iter().take(1));
    let mesh = (points, faces);
    let closed = build(&mesh, MeshOptions::new().close_holes()).unwrap();
    closed.check_interior().unwrap();
    assert!((share_in(&closed, 0.0, 0.5) - 0.125).abs() < 0.005);
}

/// A ball like a file from a scanner: each triangle has its own corners, they
/// are moved a little, and the top is missing.
#[test]
fn a_scan_with_cracks_and_a_round_hole() {
    let corners = Sphere::new(1.0, [0.0; 3]).unwrap().sample_surface(2000, 1);
    let hull = Mesh::convex_hull(&corners).unwrap();
    let is_kept = |t: &&[[f64; 3]; 3]| t.iter().any(|p| p[2] < 0.8);
    let kept: Vec<_> = hull.triangles().iter().filter(is_kept).collect();
    let points: Points = kept
        .iter()
        .flat_map(|t| t.iter())
        .enumerate()
        .map(|(i, p)| p.map(|v| v + 1e-9 * (i * 7 % 10) as f64))
        .collect();
    let faces: Faces = (0..kept.len())
        .map(|i| vec![3 * i, 3 * i + 1, 3 * i + 2])
        .collect();
    let mesh = (points, faces);
    for options in [join(1e-7), join(1e-7).fill_overlaps()] {
        let solid = build(&mesh, options.close_holes()).unwrap();
        solid.check_interior().unwrap();
        let points = solid.sample_interior(100_000, 1);
        assert!(points.iter().all(|p| p[2] < 0.9));
        // The volume of a ball below a height h is π (2/3 + h - h³/3).
        let below = points.iter().filter(|p| p[2] < 0.0).count() as f64 / 100_000.0;
        let h: f64 = 0.8;
        let expected = (2.0 / 3.0) / (2.0 / 3.0 + h - h.powi(3) / 3.0);
        assert!((below - expected).abs() < 0.01, "{below} {expected}");
    }
}

#[test]
fn a_hole_with_a_twisted_outline_is_refused() {
    // The sides of a prism. Its top is an outline that crosses itself.
    let top = [[0.0, 0.0], [1.0, 1.0], [1.0, 0.0], [0.0, 1.0]];
    let points = [0.0, 1.0].map(|z| top.map(|[x, y]| [x, y, z])).concat();
    let faces = (0..4)
        .map(|i| vec![i, (i + 1) % 4, (i + 1) % 4 + 4, i + 4])
        .collect();
    let error = build(&(points, faces), MeshOptions::new().close_holes()).unwrap_err();
    assert_eq!(error, ShapeError::HoleNotClosed([0, 1]));
    assert!(error.to_string().contains("add the missing faces"));
}

#[test]
fn parts_that_overlap_count_once() {
    let mesh = both(cube(0.0, 2.0), cube(1.0, 3.0));
    let odd = Mesh::new(&mesh.0, &mesh.1).unwrap();
    assert_eq!(share_in(&odd, 1.0, 2.0), 0.0);
    let filled = build(&mesh, fill()).unwrap();
    assert!((share_in(&filled, 1.0, 2.0) - 1.0 / 15.0).abs() < 0.004);

    // The same cube twice, and a cube fully inside another one.
    for (first, second, triangles) in [
        (cube(0.0, 2.0), cube(0.0, 2.0), 12),
        (cube(0.0, 2.0), cube(0.5, 1.0), 12),
        (cube(0.5, 1.0), cube(0.0, 2.0), 12),
    ] {
        let filled = build(&both(first, second), fill()).unwrap();
        assert_eq!(filled.triangles().len(), triangles);
        assert!((share_in(&filled, 0.0, 1.0) - 0.125).abs() < 0.005);
        let surface = filled.sample_surface(1000, 1);
        assert!(surface
            .iter()
            .all(|p| p.iter().any(|v| *v == 0.0 || *v == 2.0)));
    }
}

#[test]
fn a_cavity_needs_faces_that_point_into_it() {
    let hollow = both(cube(0.0, 3.0), inward(cube(1.0, 2.0)));
    // The same solid inside out, and with a cube in the cavity.
    let island = both(hollow.clone(), cube(1.25, 1.75));
    for (mesh, triangles) in [(hollow.clone(), 24), (inward(hollow), 24), (island, 36)] {
        let filled = build(&mesh, fill()).unwrap();
        assert_eq!(filled.triangles().len(), triangles);
        let expected = if triangles == 36 { 0.125 / 26.125 } else { 0.0 };
        assert!((share_in(&filled, 1.0, 2.0) - expected).abs() < 0.002);
    }
}

#[test]
fn unclear_directions_are_refused() {
    let is_unclear = |mesh: &(Points, Faces)| {
        matches!(build(mesh, fill()), Err(ShapeError::UnclearDirections(_)))
    };
    // A part that is inside out crosses another part.
    assert!(is_unclear(&both(cube(0.0, 2.0), inward(cube(1.0, 3.0)))));
    // Alone, or when it only touches, there is no doubt.
    let far = both(cube(0.0, 1.0), inward(cube(2.0, 3.0)));
    let mesh = build(&far, fill()).unwrap();
    assert!((share_in(&mesh, 0.0, 1.0) - 0.5).abs() < 0.01);

    // The faces of the inner cube do not agree: a cavity, or not?
    let mut inner = cube(1.0, 2.0);
    inner.1[2].reverse();
    assert!(is_unclear(&both(cube(0.0, 3.0), inner.clone())));
    assert!(is_unclear(&both(inner.clone(), cube(0.0, 3.0))));
    // The same cube is clear when it is not inside the other one.
    assert!(!is_unclear(&both(cube(0.0, 1.5), inner)));

    // Two parts share an edge, and one of them is inside out: each part is
    // closed alone, so this is still clear.
    let (points, faces) = cube(0.0, 1.0);
    let mut all = points.clone();
    all.extend(points.iter().map(|[x, y, z]| [x + 1.0, y + 1.0, *z]));
    let mut both_faces = faces.clone();
    let shifted = faces
        .iter()
        .map(|f| f.iter().rev().map(|i| i + 8).collect());
    both_faces.extend(shifted.collect::<Faces>());
    let mesh = build(&(all, both_faces), fill()).unwrap();
    assert!((share_in(&mesh, 0.0, 1.0) - 0.5).abs() < 0.01);
}

/// A closed surface with only one side: a Klein bottle.
#[test]
fn a_surface_with_one_side_is_refused() {
    let (n, m) = (24, 12);
    let turn = std::f64::consts::TAU;
    let mut points = Vec::new();
    for i in 0..n {
        for j in 0..m {
            let (u, v) = (turn * i as f64 / n as f64, turn * j as f64 / m as f64);
            let across = (u / 2.0).cos() * v.sin() - (u / 2.0).sin() * (2.0 * v).sin();
            let up = (u / 2.0).sin() * v.sin() + (u / 2.0).cos() * (2.0 * v).sin();
            let r = 3.0 + across;
            points.push([r * u.cos(), r * u.sin(), up]);
        }
    }
    // After a full turn, the other direction around the tube.
    let at = |i: usize, j: usize| {
        if i < n {
            i * m + j % m
        } else {
            (m - j % m) % m
        }
    };
    let mut faces: Faces = Vec::new();
    for i in 0..n {
        for j in 0..m {
            let [a, b, c, d] = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            faces.extend([vec![a, b, c], vec![a, c, d]]);
        }
    }
    let mesh = (points, faces);
    assert!(Mesh::new(&mesh.0, &mesh.1)
        .unwrap()
        .check_interior()
        .is_ok());
    let error = build(&mesh, fill()).unwrap_err();
    assert!(matches!(error, ShapeError::UnclearDirections(_)));
    assert!(error.to_string().contains("outward"));
}

#[test]
fn an_open_mesh_has_no_outside() {
    let (points, mut faces) = cube(0.0, 1.0);
    faces.pop();
    let mesh = (points, faces);
    assert_eq!(build(&mesh, fill()), Err(ShapeError::OpenMesh([1, 3])));
    let closed = build(&mesh, fill().close_holes()).unwrap();
    assert!((share_in(&closed, 0.0, 0.5) - 0.125).abs() < 0.005);
}

/// Two cubes with a crack between them. After the join, they share a face.
#[test]
fn all_the_options_work_together() {
    let (points, mut faces) = both(cube(0.0, 1.0), cube(0.0, 1.0));
    let points: Points = points
        .iter()
        .enumerate()
        .map(|(i, [x, y, z])| [if i < 8 { *x } else { x + 1.0 + 1e-8 }, *y, *z])
        .collect();
    // The far side of the second cube is missing.
    faces.pop();
    let mesh = (points, faces);
    assert_eq!(build(&mesh, join(1e-6)), Err(ShapeError::JoinedFaces(10)));
    let solid = build(&mesh, join(1e-6).close_holes().fill_overlaps()).unwrap();
    solid.check_interior().unwrap();
    assert_eq!(solid.triangles().len(), 20);
    for p in solid.sample_surface(10_000, 1) {
        assert!(p[0] != 1.0, "{p:?} is between the cubes");
    }
}

#[test]
fn points_do_not_depend_on_threads() {
    let mesh = both(both(cube(0.0, 2.0), cube(1.0, 3.0)), cube(1.5, 1.8));
    let tilted = |[x, y, z]: &[f64; 3]| [0.8 * x - 0.6 * z, *y, 0.6 * x + 0.8 * z];
    let mesh = (mesh.0.iter().map(tilted).collect(), mesh.1);
    let run = |threads| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads);
        pool.build().unwrap().install(|| {
            let solid = build(&mesh, fill()).unwrap();
            (
                solid.sample_interior(50_000, 7),
                solid.sample_surface(50_000, 7),
            )
        })
    };
    let one = run(1);
    assert_eq!(one, run(8));
    let solid = build(&mesh, fill()).unwrap();
    for n in [1, 16_384, 16_385] {
        assert_eq!(solid.sample_surface(n, 7), one.1[..n]);
    }
}
