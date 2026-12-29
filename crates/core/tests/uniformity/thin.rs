//! Meshes with thin walls. The package cuts them into exact pieces.

use std::f64::consts::TAU;

use ubiquitous_umbrella::{Mesh, Shape, Sphere};

use crate::{
    checks::{is_uniform, unit_points, N},
    mesh::{both, cross, cuboid_mesh, dot, minus, moments, turn, turn_back, Faces, Points},
};

/// Turns a mesh, and turns the points back.
fn sample_turned((points, faces): &(Points, Faces)) -> Points {
    let turned: Points = points.iter().map(|p| turn(*p)).collect();
    let mesh = Mesh::new(&turned, faces).unwrap();
    let points = mesh.sample_interior(N, 1);
    // The even points must pass the same checks. Half of each is enough.
    let even = mesh.sample_interior_even(N / 2, 1);
    let half = points.into_iter().take(N / 2);
    half.chain(even).map(turn_back).collect()
}

/// The 6 walls of a hollow box: their lowest and highest corners.
fn walls(size: [f64; 3], wall: f64) -> [[[f64; 3]; 2]; 6] {
    let [x, y, z] = size;
    let (u, v, w) = (x - wall, y - wall, z - wall);
    [
        [[0.0, 0.0, 0.0], [x, y, wall]],
        [[0.0, 0.0, w], [x, y, z]],
        [[0.0, 0.0, wall], [x, wall, w]],
        [[0.0, v, wall], [x, y, w]],
        [[0.0, wall, wall], [wall, v, w]],
        [[u, wall, wall], [x, v, w]],
    ]
}

/// (volume of the walls before the point, position across the wall)
fn unit_in_walls(p: &[f64; 3], walls: &[[[f64; 3]; 2]; 6]) -> [f64; 3] {
    let volume = |[low, high]: &[[f64; 3]; 2]| (0..3).map(|i| high[i] - low[i]).product::<f64>();
    // The wall that the point is the least outside of. For a point inside a
    // wall, rounding can still give a tiny distance.
    let outside = |[low, high]: &[[f64; 3]; 2]| {
        let distance = |i: usize| (low[i] - p[i]).max(p[i] - high[i]);
        (0..3).map(distance).fold(f64::NEG_INFINITY, f64::max)
    };
    let nearest = |i: &usize, j: &usize| outside(&walls[*i]).total_cmp(&outside(&walls[*j]));
    let wall = (0..6).min_by(nearest).unwrap();
    assert!(outside(&walls[wall]) < 1e-14, "{p:?} is not in a wall");
    let before: f64 = walls[..wall].iter().map(volume).sum();
    let total: f64 = walls.iter().map(volume).sum();
    let [low, high] = walls[wall];
    let [x, y, z] = [0, 1, 2].map(|i| (p[i] - low[i]) / (high[i] - low[i]));
    [(before + volume(&walls[wall]) * x) / total, y, z]
}

const SIZE: [f64; 3] = [2.0, 1.0, 1.5];

#[test]
fn hollow_box() {
    for wall in [1e-3, 1e-6, 1e-9, 1e-12] {
        let inner = cuboid_mesh([wall; 3], SIZE.map(|s| s - wall));
        let mesh = both(cuboid_mesh([0.0; 3], SIZE), inner);
        let walls = walls(SIZE, wall);
        let units: Vec<_> = sample_turned(&mesh)
            .iter()
            .map(|p| unit_in_walls(p, &walls))
            .collect();
        assert!(is_uniform(&units), "wall of {wall}");
    }
}

/// Wrong: each wall gets the same number of points.
#[test]
fn checks_reject_same_number_of_points_in_each_wall() {
    let walls = walls(SIZE, 1e-6);
    let numbers = unit_points();
    let units: Vec<_> = numbers
        .iter()
        .zip(numbers.iter().rev())
        .map(|([pick, a, b], [c, _, _])| {
            let [low, high] = walls[(pick * 6.0).min(5.0) as usize];
            let shares = [a, b, c];
            let p = [0, 1, 2].map(|i| low[i] + shares[i] * (high[i] - low[i]));
            unit_in_walls(&p, &walls)
        })
        .collect();
    assert!(!is_uniform(&units));
}

/// A folded plate that is 3 times thicker at one end. Its foot goes up and
/// down, but this moves the points of a vertical line together. So the volume
/// does not change. The part of the volume before x is (x + x²) / 2 for a
/// thickness of 1 + 2x, up to x = 1.
#[test]
fn folded_plate_with_a_thickness_that_varies() {
    let folds = [0.0, 0.2, -0.1, 0.25, 0.1];
    let foot = |x: f64| {
        let part = (x * 4.0).floor().clamp(0.0, 3.0);
        let [from, to] = [0, 1].map(|i| folds[part as usize + i]);
        from + (x * 4.0 - part) * (to - from)
    };
    for thickness in [1e-2, 1e-4, 1e-6, 1e-10] {
        let height = |x: f64| thickness * (1.0 + 2.0 * x);
        let points: Points = (0..5)
            .flat_map(|i| {
                let x = f64::from(i) / 4.0;
                let (low, high) = (foot(x), foot(x) + height(x));
                [[x, 0.0, low], [x, 1.0, low], [x, 1.0, high], [x, 0.0, high]]
            })
            .collect();
        let sides = (0..4).flat_map(|i| {
            (0..4).map(move |k| {
                let [a, b] = [4 * i + k, 4 * i + (k + 1) % 4];
                vec![a, b, b + 4, a + 4]
            })
        });
        let faces = sides.chain([vec![0, 1, 2, 3], vec![16, 17, 18, 19]]);
        let units: Vec<_> = sample_turned(&(points, faces.collect()))
            .iter()
            .map(|&[x, y, z]| [(x + x * x) / 2.0, y, (z - foot(x)) / height(x)])
            .collect();
        assert!(is_uniform(&units), "thickness of {thickness}");
    }
}

/// The convex hull of points on a ball, with its faces turned outward.
fn ball(corners: usize) -> (Points, Faces) {
    let points = Sphere::new(1.0, [0.0; 3])
        .unwrap()
        .sample_surface(corners, 1);
    let hull = Mesh::convex_hull(&points).unwrap();
    let points = hull.vertices().to_vec();
    let number = |p: &[f64; 3]| points.iter().position(|q| p == q).unwrap();
    let faces = hull.triangles().iter().map(|[a, b, c]| {
        let [i, j, k] = [a, b, c].map(number);
        if dot(*a, cross(*b, *c)) > 0.0 {
            vec![i, j, k]
        } else {
            vec![i, k, j]
        }
    });
    let faces = faces.collect();
    (points, faces)
}

/// Puts a second mesh inside, with its faces turned to the cavity.
fn hollow(outer: (Points, Faces), mut inner: (Points, Faces)) -> (Points, Faces) {
    for face in &mut inner.1 {
        face.reverse();
    }
    both(outer, inner)
}

/// A shell between a ball with flat faces and a smaller copy of it. The planes
/// from the center to the edges cut it into one sector for each face. The
/// volume of a sector is a share of the pyramid from the center to the face.
#[test]
fn shell_cut_into_sectors() {
    let (points, faces) = ball(150);
    let corners: Vec<_> = faces
        .iter()
        .map(|f| [0, 1, 2].map(|i| points[f[i]]))
        .collect();
    let volumes = corners.iter().map(|[a, b, c]| dot(*a, cross(*b, *c)));
    let volumes: Vec<f64> = volumes.collect();
    let total: f64 = volumes.iter().sum();
    for wall in [1e-2, 1e-4, 1e-7, 1e-10] {
        let small = 1.0 - wall;
        let inner = points.iter().map(|p| p.map(|v| v * small)).collect();
        let mesh = hollow((points.clone(), faces.clone()), (inner, faces.clone()));
        let units: Vec<_> = sample_turned(&mesh)
            .iter()
            .map(|p| {
                // The shares of the 3 corners in p. All are positive only in
                // the sector of p.
                let shares = |[a, b, c]: &[[f64; 3]; 3], volume: f64| {
                    [[b, c], [c, a], [a, b]].map(|[q, r]| dot(*p, cross(*q, *r)) / volume)
                };
                let lowest = |i: usize| {
                    let [r, s, t] = shares(&corners[i], volumes[i]);
                    r.min(s).min(t)
                };
                let sector = (0..corners.len())
                    .max_by(|i, j| lowest(*i).total_cmp(&lowest(*j)))
                    .unwrap();
                let [r, s, t] = shares(&corners[sector], volumes[sector]);
                // The sum is 1 on the outer face.
                let depth = (1.0 - (r + s + t)) / wall;
                assert!((-1e-3..1.0 + 1e-3).contains(&depth), "{depth}");
                let before: f64 = volumes[..sector].iter().sum();
                let across = (1.0 - r / (r + s + t)).powi(2);
                let along = before + volumes[sector] * across;
                // The volume below a depth grows with the cube of the size.
                let cube = |x: f64| x * (3.0 - 3.0 * x + x * x);
                let depth = cube(wall * depth) / cube(wall);
                [along / total, s / (s + t), depth]
            })
            .collect();
        assert!(is_uniform(&units), "wall of {wall}");
    }
}

/// Compares the means of x, y, z, x², y², z² and xy with the exact ones.
fn has_right_means(mesh: &(Points, Faces)) -> bool {
    let (points, faces) = mesh;
    let turned = points.iter().map(|p| turn(*p)).collect();
    [points.clone(), turned].iter().all(|points: &Points| {
        let mesh = Mesh::new(points, faces).unwrap();
        let (_, expected) = moments(mesh.triangles());
        let samples = mesh.sample_interior(N, 1);
        let n = samples.len() as f64;
        (0..7).all(|i| {
            let value = |[x, y, z]: &[f64; 3]| [*x, *y, *z, x * x, y * y, z * z, x * y][i];
            let mean = samples.iter().map(value).sum::<f64>() / n;
            let square = samples.iter().map(|p| value(p).powi(2)).sum::<f64>() / n;
            let deviation = ((square - mean * mean) / n).sqrt();
            (mean - expected[i]).abs() < 4.0 * deviation
        })
    })
}

fn torus(tube: f64) -> (Points, Faces) {
    let (n, m) = (40, 16);
    let points = (0..n * m).map(|k| {
        let along = TAU * (k / m) as f64 / n as f64;
        let around = TAU * (k % m) as f64 / m as f64;
        let r = 1.0 + tube * around.cos();
        [r * along.cos(), r * along.sin(), tube * around.sin()]
    });
    let faces = (0..n * m).flat_map(|k| {
        let at = |i: usize, j: usize| (k / m + i) % n * m + (k % m + j) % m;
        let [a, b, c, d] = [at(0, 0), at(1, 0), at(1, 1), at(0, 1)];
        [vec![a, b, c], vec![a, c, d]]
    });
    (points.collect(), faces.collect())
}

/// A wall that follows a sine curve. Its foot is not level.
fn bent_wall(wall: f64) -> (Points, Faces) {
    let n = 200;
    let points = (0..=n).flat_map(|i| {
        let x = 9.0 * i as f64 / n as f64;
        let slope = x.cos();
        let length = slope.hypot(1.0);
        [(0.0, 0.0), (0.0, 1.0), (wall, 1.0), (wall, 0.0)].map(|(away, z)| {
            [
                x - away * slope / length,
                x.sin() + away / length,
                z + 0.1 * x,
            ]
        })
    });
    let sides = (0..n).flat_map(|i| {
        (0..4).flat_map(move |k| {
            let [a, b] = [4 * i + k, 4 * i + (k + 1) % 4];
            [vec![a, b, b + 4], vec![a, b + 4, a + 4]]
        })
    });
    let ends = [
        vec![2, 1, 0],
        vec![3, 2, 0],
        vec![4 * n, 4 * n + 1, 4 * n + 2],
        vec![4 * n, 4 * n + 2, 4 * n + 3],
    ];
    (points.collect(), sides.chain(ends).collect())
}

#[test]
fn thin_shapes_have_the_right_means() {
    for thin in [1e-3f64, 1e-5, 1e-8] {
        // The volume of the tube is the square of its radius.
        let tube = thin.sqrt() / 10.0;
        assert!(has_right_means(&torus(tube)), "thin torus, {tube}");
        let shell = hollow(torus(0.4), torus(0.4 - thin));
        assert!(has_right_means(&shell), "hollow torus, {thin}");
        assert!(has_right_means(&bent_wall(thin)), "bent wall, {thin}");

        let (points, faces) = ball(300);
        let varies = points
            .iter()
            .map(|p| p.map(|v| v * (1.0 - thin * (1.1 + p[0]))));
        let varies = (varies.collect(), faces.clone());
        assert!(
            has_right_means(&hollow((points, faces), varies)),
            "thickness that varies, {thin}"
        );
    }
}

/// The faces of the two sides have nothing in common.
#[test]
fn the_two_sides_of_a_shell_can_have_different_faces() {
    // `moments` needs triangles that keep the direction of the faces.
    let (corners, sides) = cuboid_mesh([-1.0; 3], [1.0; 3]);
    let halves = |f: &Vec<usize>| [vec![f[0], f[1], f[2]], vec![f[0], f[2], f[3]]];
    let cube = (corners, sides.iter().flat_map(halves).collect::<Faces>());
    for wall in [1e-3, 1e-6] {
        // Each side of the inner cube has a grid of 7 by 7 squares.
        let n = 7;
        let mut points = Vec::new();
        let mut faces = Vec::new();
        for axis in 0..3 {
            for side in [-1.0, 1.0] {
                let first = points.len();
                for k in 0..(n + 1) * (n + 1) {
                    let place = |i: usize| 2.0 * i as f64 / n as f64 - 1.0;
                    let mut p = [0.0; 3];
                    p[axis] = side;
                    p[(axis + 1) % 3] = place(k / (n + 1));
                    p[(axis + 2) % 3] = place(k % (n + 1));
                    points.push(p.map(|v| v * (1.0 - wall)));
                }
                for k in 0..n * n {
                    let a = first + k / n * (n + 1) + k % n;
                    let (b, c, d) = (a + n + 1, a + n + 2, a + 1);
                    if side > 0.0 {
                        faces.extend([vec![a, b, c], vec![a, c, d]]);
                    } else {
                        faces.extend([vec![c, b, a], vec![d, c, a]]);
                    }
                }
            }
        }
        assert!(has_right_means(&hollow(cube.clone(), (points, faces))));
    }
}

/// The means must see a wall that gets too few points.
#[test]
fn the_means_reject_a_missing_part() {
    let mesh = torus(1e-5);
    let (points, faces) = &mesh;
    let solid = Mesh::new(points, faces).unwrap();
    let (_, expected) = moments(solid.triangles());
    let all = solid.sample_interior(N, 1);
    let kept: Points = all
        .into_iter()
        .filter(|p| minus(*p, [1.0, 0.0, 0.0]).iter().any(|v| v.abs() > 0.05))
        .collect();
    let mean = kept.iter().map(|p| p[0]).sum::<f64>() / kept.len() as f64;
    let deviation = (0.5 / kept.len() as f64).sqrt();
    assert!((mean - expected[0]).abs() > 4.0 * deviation);
}
