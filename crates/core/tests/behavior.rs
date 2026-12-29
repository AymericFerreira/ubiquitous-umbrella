use ubiquitous_umbrella::{
    Capsule, Cone, Cuboid, Cylinder, Disk, Ellipsoid, Mesh, Polygon, Rectangle, Shape, ShapeError,
    Sphere, Tetrahedron, Torus, Triangle, Triangle3D, BLOCK,
};

fn sphere() -> Sphere {
    Sphere::new(2.0, [1.0, 2.0, 3.0]).unwrap()
}

#[test]
fn number_of_threads_does_not_change_the_points() {
    let run = |threads| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap()
            .install(|| {
                (
                    sphere().sample_interior(100_000, 7),
                    sphere().sample_surface(100_000, 7),
                )
            })
    };
    assert_eq!(run(1), run(8));
}

#[test]
fn asking_for_more_points_keeps_the_first_ones() {
    let long = sphere().sample_interior(50_000, 7);
    for n in [0, 1, 16_384, 16_385, 40_000] {
        assert_eq!(sphere().sample_interior(n, 7), long[..n]);
    }
}

/// The surface of an ellipsoid needs more random numbers for some points.
#[test]
fn points_do_not_depend_on_threads_or_on_the_request_for_an_ellipsoid() {
    let ellipsoid = Ellipsoid::new([3.0, 1.0, 0.1], [0.0; 3]).unwrap();
    let run = |threads| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap()
            .install(|| ellipsoid.sample_surface(100_000, 7))
    };
    let long = run(1);
    assert_eq!(long, run(8));
    for n in [1, 16_384, 16_385, 40_000] {
        assert_eq!(ellipsoid.sample_surface(n, 7), long[..n]);
    }
}

#[test]
fn blocks_and_seeds_give_different_points() {
    let points = sphere().sample_interior(16_384 * 2, 7);
    assert_ne!(points[..16_384], points[16_384..]);
    assert_ne!(points, sphere().sample_interior(16_384 * 2, 8));
}

#[test]
fn interior_and_surface_do_not_share_random_numbers() {
    let disk = Disk::new(1.0, [0.0; 2]).unwrap();
    let mean_product: f64 = disk
        .sample_interior(100_000, 7)
        .iter()
        .zip(disk.sample_surface(100_000, 7))
        .map(|(a, b)| a[0] * b[0] + a[1] * b[1])
        .sum::<f64>()
        / 100_000.0;
    assert!(mean_product.abs() < 0.01);
}

#[test]
fn bad_values_are_refused() {
    for radius in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(Disk::new(radius, [0.0; 2]), Err(ShapeError::InvalidRadius));
        assert_eq!(
            Sphere::new(radius, [0.0; 3]),
            Err(ShapeError::InvalidRadius)
        );
    }
    assert_eq!(
        Disk::new(1.0, [0.0, f64::NAN]),
        Err(ShapeError::InvalidCenter)
    );
    assert_eq!(
        Sphere::new(1.0, [0.0, 0.0, f64::INFINITY]),
        Err(ShapeError::InvalidCenter)
    );
    for size in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            Rectangle::new([1.0, size], [0.0; 2]),
            Err(ShapeError::InvalidSize)
        );
    }
    assert_eq!(
        Cuboid::new([1.0, 1.0, 0.0], [0.0; 3]),
        Err(ShapeError::InvalidSize)
    );
    for flat in [[[1.0; 2]; 3], [[0.1, 0.1], [0.2, 0.2], [0.7, 0.7]]] {
        assert_eq!(Triangle::new(flat), Err(ShapeError::FlatTriangle));
    }
    assert_eq!(
        Triangle::new([[0.0, 0.0], [1.0, 0.0], [0.0, f64::NAN]]),
        Err(ShapeError::InvalidVertex)
    );
    assert_eq!(
        Cylinder::new(0.0, 1.0, [0.0; 3]),
        Err(ShapeError::InvalidRadius)
    );
    assert_eq!(
        Cylinder::new(1.0, 0.0, [0.0; 3]),
        Err(ShapeError::InvalidHeight)
    );
}

/// Checks that all the points are finite and between two corners.
fn assert_in_box<const D: usize>(shape: &impl Shape<D>, low: [f64; D], high: [f64; D]) {
    for points in [
        shape.sample_interior(1000, 7),
        shape.sample_surface(1000, 7),
    ] {
        for p in points {
            assert!(
                (0..D).all(|i| low[i] <= p[i] && p[i] <= high[i]),
                "{p:?} is outside"
            );
        }
    }
}

#[test]
fn flat_tetrahedrons_are_refused() {
    for flat in [
        [[1.0; 3]; 4],
        [[0.1; 3], [0.2; 3], [0.7; 3], [0.9; 3]],
        [
            [0.0, 0.0, 0.3],
            [1.0, 0.0, 0.3],
            [0.0, 1.0, 0.3],
            [1.0, 1.0, 0.3],
        ],
    ] {
        assert_eq!(Tetrahedron::new(flat), Err(ShapeError::FlatTetrahedron));
    }
    let mut vertices = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    vertices[2][1] = f64::INFINITY;
    assert_eq!(Tetrahedron::new(vertices), Err(ShapeError::InvalidVertex));
}

#[test]
fn tetrahedrons_can_be_huge_tiny_or_thin() {
    for size in [1.7e308, 1e-300] {
        let vertices = [
            [-size, -size, -size],
            [size, size, -size],
            [size, -size, size],
            [-size, size, size],
        ];
        let tetrahedron = Tetrahedron::new(vertices).unwrap();
        assert_in_box(&tetrahedron, [-size; 3], [size; 3]);
    }
    let needle = [
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1e-9, 0.0],
        [0.0, 0.0, 1e-9],
    ];
    assert_in_box(
        &Tetrahedron::new(needle).unwrap(),
        [0.0; 3],
        [1.0, 1e-9, 1e-9],
    );
}

#[test]
fn bad_polygons_are_refused() {
    let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    for n in 0..3 {
        assert_eq!(Polygon::new(&square[..n]), Err(ShapeError::TooFewVertices));
    }
    let mut infinite = square;
    infinite[1][0] = f64::INFINITY;
    assert_eq!(Polygon::new(&infinite), Err(ShapeError::InvalidVertex));

    let same = vec![[1.0; 2]; 4];
    let on_one_line = [0.1, 0.9, 0.2, 0.7].map(|v| [v, v]).to_vec();
    for flat in [same, on_one_line] {
        assert_eq!(Polygon::new(&flat), Err(ShapeError::FlatPolygon));
    }

    let crossed = vec![[0.0, 0.0], [1.0, 1.0], [1.0, 0.0], [0.0, 1.0]];
    let first_vertex_at_the_end = [&square[..], &square[..1]].concat();
    let vertex_twice_in_a_row = [&square[..2], &square[1..]].concat();
    let vertex_on_an_edge = [&square[..], &[[0.5, 0.0]]].concat();
    let vertex_on_a_vertex = [&square[..], &[[0.5, 0.5], [1.0, 0.0], [0.4, 0.5]]].concat();
    let spike = [&square[..2], &[[2.0, 0.0], [1.0, 0.0]], &square[2..]].concat();
    let spike_back = [&square[..2], &[[0.5, 0.0]], &square[2..]].concat();
    for bad in [
        crossed,
        first_vertex_at_the_end,
        vertex_twice_in_a_row,
        vertex_on_an_edge,
        vertex_on_a_vertex,
        spike,
        spike_back,
    ] {
        assert_eq!(
            Polygon::new(&bad),
            Err(ShapeError::SelfIntersectingPolygon),
            "{bad:?}"
        );
    }
}

#[test]
fn polygons_can_be_huge_or_tiny() {
    for size in [1.7e308, 1e-300] {
        let arrow = [[-size, -size], [size, 0.0], [-size, size], [0.0, 0.0]];
        assert_in_box(&Polygon::new(&arrow).unwrap(), [-size; 2], [size; 2]);
    }
}

#[test]
fn polygons_can_have_vertices_on_straight_sides() {
    // -0 and 0 are the same place, but not the same bits.
    let square = [
        [0.0, 0.0],
        [0.5, 0.0],
        [1.0, 0.0],
        [1.0, 1.0],
        [0.0, 1.0],
        [-0.0, 0.7],
        [-0.0, 0.2],
    ];
    for start in 0..square.len() {
        let mut square = square;
        square.rotate_left(start);
        assert_in_box(&Polygon::new(&square).unwrap(), [0.0; 2], [1.0; 2]);
        square.reverse();
        assert_in_box(&Polygon::new(&square).unwrap(), [0.0; 2], [1.0; 2]);
    }
}

#[test]
fn bad_ellipsoids_are_refused() {
    for radius in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        for axis in 0..3 {
            let mut radii = [1.0; 3];
            radii[axis] = radius;
            assert_eq!(
                Ellipsoid::new(radii, [0.0; 3]),
                Err(ShapeError::InvalidRadii)
            );
        }
    }
    assert_eq!(
        Ellipsoid::new([1.0; 3], [0.0, f64::NAN, 0.0]),
        Err(ShapeError::InvalidCenter)
    );
}

#[test]
fn ellipsoids_can_be_huge_tiny_or_thin() {
    for radii in [
        [1.7e308; 3],
        [1e-300; 3],
        [1e300, 1e-300, 1.0],
        [1e-300, 1e-300, 1e300],
    ] {
        let ellipsoid = Ellipsoid::new(radii, [0.0; 3]).unwrap();
        assert_in_box(&ellipsoid, radii.map(|r| -r), radii);
    }
}

#[test]
fn bad_toruses_are_refused() {
    for radius in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        for (major, minor) in [(radius, 1.0), (1.0, radius)] {
            assert_eq!(
                Torus::new(major, minor, [0.0; 3]),
                Err(ShapeError::InvalidRadius)
            );
        }
    }
    assert_eq!(
        Torus::new(1.0, 1.1, [0.0; 3]),
        Err(ShapeError::MinorRadiusTooLarge)
    );
    assert_eq!(
        Torus::new(1.0, 0.5, [f64::NAN, 0.0, 0.0]),
        Err(ShapeError::InvalidCenter)
    );
}

#[test]
fn toruses_can_be_huge_tiny_or_thin() {
    for (major, minor) in [(8e307, 8e307), (1e-300, 1e-300), (1e300, 1e-300)] {
        let torus = Torus::new(major, minor, [0.0; 3]).unwrap();
        let wide = major + minor;
        assert_in_box(&torus, [-wide, -wide, -minor], [wide, wide, minor]);
    }
}

#[test]
fn bad_cones_are_refused() {
    for size in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            Cone::new(size, 1.0, [0.0; 3]),
            Err(ShapeError::InvalidRadius)
        );
        assert_eq!(
            Cone::new(1.0, size, [0.0; 3]),
            Err(ShapeError::InvalidHeight)
        );
    }
    assert_eq!(
        Cone::new(1.0, 1.0, [0.0, 0.0, f64::INFINITY]),
        Err(ShapeError::InvalidCenter)
    );
}

#[test]
fn cones_can_be_huge_tiny_or_thin() {
    for (radius, height) in [
        (1.7e308, 1.7e308),
        (1e-300, 1e-300),
        (1e300, 1e-300),
        (1e-300, 1e300),
    ] {
        let cone = Cone::new(radius, height, [0.0; 3]).unwrap();
        let top = height / 2.0;
        assert_in_box(&cone, [-radius, -radius, -top], [radius, radius, top]);
    }
}

#[test]
fn the_tip_of_a_cone_is_at_the_top() {
    let points = Cone::new(1.0, 2.0, [0.0; 3])
        .unwrap()
        .sample_interior(1000, 7);
    assert!(points
        .iter()
        .all(|[x, y, z]| x.hypot(*y) <= (1.0 - z) / 2.0 + 1e-12));
}

#[test]
fn bad_capsules_are_refused() {
    for size in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            Capsule::new(size, 1.0, [0.0; 3]),
            Err(ShapeError::InvalidRadius)
        );
        assert_eq!(
            Capsule::new(1.0, size, [0.0; 3]),
            Err(ShapeError::InvalidHeight)
        );
    }
    assert_eq!(
        Capsule::new(1.0, 1.0, [0.0, f64::NAN, 0.0]),
        Err(ShapeError::InvalidCenter)
    );
}

#[test]
fn capsules_can_be_huge_tiny_or_thin() {
    for (radius, height) in [
        (8e307, 1.7e308),
        (1e-300, 1e-300),
        (1e300, 1e-300),
        (1e-300, 1e300),
    ] {
        let capsule = Capsule::new(radius, height, [0.0; 3]).unwrap();
        let top = height / 2.0 + radius;
        assert_in_box(&capsule, [-radius, -radius, -top], [radius, radius, top]);
    }
}

#[test]
fn bad_3d_triangles_are_refused() {
    for flat in [[[1.0; 3]; 3], [[0.1; 3], [0.2; 3], [0.7; 3]]] {
        assert_eq!(Triangle3D::new(flat), Err(ShapeError::FlatTriangle));
    }
    assert_eq!(
        Triangle3D::new([[0.0; 3], [1.0, 0.0, 0.0], [0.0, f64::NAN, 0.0]]),
        Err(ShapeError::InvalidVertex)
    );
}

#[test]
fn triangles_in_3d_can_be_huge_or_tiny() {
    for size in [1.7e308, 1e-300] {
        let vertices = [
            [-size, -size, -size],
            [size, size, -size],
            [size, -size, size],
        ];
        let triangle = Triangle3D::new(vertices).unwrap();
        assert_in_box(&triangle, [-size; 3], [size; 3]);
    }
}

#[test]
fn a_level_3d_triangle_gives_level_points() {
    let level = 0.3;
    let vertices = [[0.1, 0.0, level], [1.0, 0.0, level], [0.0, 1.0, level]];
    let triangle = Triangle3D::new(vertices).unwrap();
    assert_in_box(&triangle, [0.0, 0.0, level], [1.0, 1.0, level]);
}

#[test]
fn columns_hold_the_same_points() {
    let sphere = Sphere::new(2.0, [1.0, 2.0, 3.0]).unwrap();
    for n in [0, 1, BLOCK, BLOCK + 1, 3 * BLOCK + 5] {
        let mut inside = vec![0.0; 3 * n];
        let mut surface = vec![0.0; 3 * n];
        sphere.fill_interior_columns(&mut inside, 7);
        sphere.fill_surface_columns(&mut surface, 7);
        for (columns, points) in [
            (inside, sphere.sample_interior(n, 7)),
            (surface, sphere.sample_surface(n, 7)),
        ] {
            for (i, point) in points.iter().enumerate() {
                assert_eq!([columns[i], columns[n + i], columns[2 * n + i]], *point);
            }
        }
    }
}

/// These points were made before polygons could have holes.
#[test]
fn polygons_without_holes_keep_their_points() {
    // Whole numbers and basic operations, so every system gives these bits.
    let vertices = [
        [3.0, -7.0],
        [8.0, -6.5],
        [6.0, -5.5],
        [7.5, -2.0],
        [5.0, -4.0],
        [2.0, -3.0],
    ];
    let polygon = Polygon::new(&vertices).unwrap();
    let start = 0xcbf2_9ce4_8422_2325u64;
    let hash = polygon
        .sample_interior(40_000, 7)
        .iter()
        .flatten()
        .fold(start, |hash, v| {
            (hash ^ v.to_bits()).wrapping_mul(0x100_0000_01b3)
        });
    assert_eq!(hash, 0x9260_cd45_377f_5b6c);
    let no_holes: [[[f64; 2]; 3]; 0] = [];
    assert_eq!(Polygon::with_holes(&vertices, &no_holes), Ok(polygon));
}

const SQUARE: [[f64; 2]; 4] = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];

fn square_hole(x: f64, y: f64, size: f64) -> Vec<[f64; 2]> {
    [[0.0, 0.0], [size, 0.0], [size, size], [0.0, size]]
        .map(|v| [x + v[0], y + v[1]])
        .to_vec()
}

#[test]
fn bad_holes_are_refused() {
    let hole = square_hole;
    let bow_tie = vec![[1.0, 1.0], [2.0, 2.0], [2.0, 1.0], [1.0, 2.0]];
    let flat = vec![[1.0, 1.0], [2.0, 2.0], [3.0, 3.0]];
    for (holes, error) in [
        (vec![vec![]], ShapeError::TooFewVertices),
        (
            vec![vec![[1.0, 1.0], [2.0, 1.0]]],
            ShapeError::TooFewVertices,
        ),
        (vec![hole(1.0, f64::NAN, 1.0)], ShapeError::InvalidVertex),
        (vec![flat], ShapeError::FlatPolygon),
        (vec![bow_tie], ShapeError::SelfIntersectingPolygon),
        (vec![hole(20.0, 1.0, 1.0)], ShapeError::HoleOutside),
        (vec![hole(-5.0, -5.0, 20.0)], ShapeError::HoleOutside),
        // On the outline, over the outline, and a corner on the outline.
        (vec![hole(0.0, 1.0, 1.0)], ShapeError::TouchingHoles),
        (vec![hole(9.5, 1.0, 1.0)], ShapeError::TouchingHoles),
        (vec![SQUARE.to_vec()], ShapeError::TouchingHoles),
        (
            vec![vec![[0.0, 5.0], [1.0, 4.0], [1.0, 6.0]]],
            ShapeError::TouchingHoles,
        ),
        // Two holes: overlap, shared side, shared corner, one in the other,
        // and the same one twice.
        (
            vec![hole(1.0, 1.0, 2.0), hole(2.0, 2.0, 2.0)],
            ShapeError::TouchingHoles,
        ),
        (
            vec![hole(1.0, 1.0, 2.0), hole(3.0, 1.0, 2.0)],
            ShapeError::TouchingHoles,
        ),
        (
            vec![hole(1.0, 1.0, 2.0), hole(3.0, 3.0, 2.0)],
            ShapeError::TouchingHoles,
        ),
        (
            vec![hole(1.0, 1.0, 5.0), hole(2.0, 2.0, 1.0)],
            ShapeError::TouchingHoles,
        ),
        (
            vec![hole(2.0, 2.0, 1.0), hole(1.0, 1.0, 5.0)],
            ShapeError::TouchingHoles,
        ),
        (vec![hole(1.0, 1.0, 2.0); 2], ShapeError::TouchingHoles),
    ] {
        assert_eq!(
            Polygon::with_holes(&SQUARE, &holes),
            Err(error),
            "{holes:?}"
        );
    }
}

#[test]
fn polygons_can_have_many_holes() {
    let holes: Vec<_> = (0..400)
        .map(|i| {
            square_hole(
                f64::from(i % 20) / 2.0 + 0.1,
                f64::from(i / 20) / 2.0 + 0.1,
                0.25,
            )
        })
        .collect();
    let polygon = Polygon::with_holes(&SQUARE, &holes).unwrap();
    assert_eq!(polygon.holes(), holes);
    let is_in_hole = |p: &[f64; 2]| {
        p.iter().all(|v| {
            let place = (v - 0.1).rem_euclid(0.5);
            1e-9 < place && place < 0.25 - 1e-9
        })
    };
    assert!(!polygon.sample_interior(20_000, 7).iter().any(is_in_hole));
    assert_in_box(&polygon, [0.0; 2], [10.0; 2]);
}

#[test]
fn polygons_with_holes_can_be_huge_tiny_or_far_away() {
    for (size, away) in [(1.7e307, 0.0), (1e-300, 0.0), (1.0, 1e12)] {
        let place = |v: [f64; 2]| v.map(|v| away + v * size);
        let outline = SQUARE.map(place);
        let hole = square_hole(4.0, 4.0, 2.0).into_iter().map(place).collect();
        let polygon = Polygon::with_holes(&outline, &[hole] as &[Vec<_>]).unwrap();
        assert_in_box(&polygon, outline[0], outline[2]);
        let [low, high] = [4.0, 6.0].map(|v| place([v; 2])[0]);
        for p in polygon.sample_interior(1000, 7) {
            assert!(p.iter().any(|v| *v <= low || *v >= high), "{p:?}");
        }
    }
}

/// The faces of a cube, as numbers of its 8 corners.
const CUBE_FACES: [[usize; 4]; 6] = [
    [0, 2, 3, 1],
    [4, 5, 7, 6],
    [0, 1, 5, 4],
    [2, 6, 7, 3],
    [0, 4, 6, 2],
    [1, 3, 7, 5],
];

fn cube(low: f64, high: f64) -> Vec<[f64; 3]> {
    (0..8)
        .map(|i| [0, 1, 2].map(|k| if i >> k & 1 == 0 { low } else { high }))
        .collect()
}

#[test]
fn bad_meshes_are_refused() {
    let new = |points: &[[f64; 3]], faces: &[Vec<usize>]| Mesh::new(points, faces);
    let points = cube(0.0, 1.0);
    let with = |face: &[usize]| {
        let mut faces: Vec<_> = CUBE_FACES.iter().map(|f| f.to_vec()).collect();
        faces.push(face.to_vec());
        faces
    };
    assert_eq!(new(&points, &[]), Err(ShapeError::NoFaces));
    assert_eq!(new(&[], &with(&[])), Err(ShapeError::UnknownVertex(0)));
    for (face, error) in [
        (&[][..], ShapeError::TooFewFaceVertices(6)),
        (&[0, 1], ShapeError::TooFewFaceVertices(6)),
        (&[0, 1, 8], ShapeError::UnknownVertex(6)),
        (&[0, 1, usize::MAX], ShapeError::UnknownVertex(6)),
        // The same corners as face 0, from another start and backwards.
        (&[1, 3, 2, 0], ShapeError::RepeatedFace(6)),
        (&[0, 1, 2, 5], ShapeError::FaceNotFlat(6)),
        (&[0, 3, 2, 1], ShapeError::SelfIntersectingFace(6)),
        (&[0, 1, 3, 1, 2], ShapeError::SelfIntersectingFace(6)),
    ] {
        assert_eq!(new(&points, &with(face)), Err(error), "{face:?}");
    }
    let mut infinite = points.clone();
    infinite[3][1] = f64::NAN;
    assert_eq!(
        Mesh::new(&infinite, &CUBE_FACES),
        Err(ShapeError::InvalidVertex)
    );
    let line = [[0.0; 3], [1.0; 3], [2.0; 3]];
    assert_eq!(Mesh::new(&line, &[[0, 1, 2]]), Err(ShapeError::FlatMesh));
    let one_place = [[1.0; 3]; 3];
    assert_eq!(
        Mesh::new(&one_place, &[[0, 1, 2]]),
        Err(ShapeError::FlatMesh)
    );
}

#[test]
fn an_open_mesh_has_a_surface_but_no_interior() {
    let points = cube(0.0, 1.0);
    let no_lid = Mesh::new(&points, &CUBE_FACES[..5]).unwrap();
    assert_eq!(no_lid.check_interior(), Err(ShapeError::OpenMesh([1, 3])));
    let surface = no_lid.sample_surface(1000, 7);
    assert!(surface.iter().any(|p| p[2] == 1.0));
    // Only the open side is empty.
    assert!(!surface
        .iter()
        .any(|p| p[0] == 1.0 && p[1] % 1.0 != 0.0 && p[2] % 1.0 != 0.0));

    // One flat face that is not convex.
    let arrow = [
        [0.0, 0.0, 2.0],
        [4.0, 0.0, 2.0],
        [1.0, 1.0, 2.0],
        [0.0, 4.0, 2.0],
    ];
    let one_face = Mesh::new(&arrow, &[[0, 1, 2, 3]]).unwrap();
    assert!(one_face.check_interior().is_err());
    for [x, y, z] in one_face.sample_surface(1000, 7) {
        assert!(z == 2.0 && (x + 3.0 * y <= 4.0 + 1e-9 || 3.0 * x + y <= 4.0 + 1e-9));
    }
}

#[test]
#[should_panic(expected = "the edge between vertices 1 and 3")]
fn interior_points_of_an_open_mesh_panic() {
    let mesh = Mesh::new(&cube(0.0, 1.0), &CUBE_FACES[..5]).unwrap();
    mesh.sample_interior(1, 7);
}

#[test]
fn a_corner_on_the_edge_of_a_neighbor_opens_a_mesh() {
    // One side is cut in two, but its neighbors do not know the new corners.
    let mut points = cube(0.0, 1.0);
    points.extend([[1.0, 0.5, 0.0], [1.0, 0.5, 1.0]]);
    let mut faces = CUBE_FACES[..5].to_vec();
    faces.extend([[1, 8, 9, 5], [8, 3, 7, 9]]);
    let mesh = Mesh::new(&points, &faces).unwrap();
    assert_eq!(mesh.check_interior(), Err(ShapeError::OpenMesh([1, 3])));
}

#[test]
fn closed_meshes_without_volume_have_no_interior() {
    // Two layers at the same place. The square is cut in two ways.
    let square = [[0.0; 3], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
    let layers = [[0, 1, 2], [0, 2, 3], [0, 1, 3], [1, 2, 3]];
    let mesh = Mesh::new(&square, &layers).unwrap();
    assert_eq!(mesh.check_interior(), Err(ShapeError::NoVolume));
    // Also when rounding gives it a very small volume.
    let turned = square.map(|[x, y, _]| [0.8 * x + 0.1, y / 3.0, 0.6 * x + 0.7 * y]);
    let mesh = Mesh::new(&turned, &layers).unwrap();
    assert_eq!(mesh.check_interior(), Err(ShapeError::NoVolume));

    // Two cubes at the same place, with other corners on the sides. All the
    // space is crossed twice.
    let mut points = cube(0.0, 1.0);
    points.extend(cube(0.0, 1.0));
    points.push([0.5, 0.5, 1.0]);
    let mut faces: Vec<_> = CUBE_FACES.iter().map(|f| f.to_vec()).collect();
    for side in CUBE_FACES {
        let [a, b, c, d] = side.map(|i| i + 8);
        // The same place, but cut into triangles.
        faces.extend([vec![a, b, c], vec![a, c, d]]);
    }
    let mesh = Mesh::new(&points, &faces).unwrap();
    assert_eq!(mesh.check_interior(), Err(ShapeError::NoVolume));
}

fn assert_same_solid(mesh: &Mesh) {
    mesh.check_interior().unwrap();
    assert_in_box(mesh, [0.0; 3], [1.0; 3]);
    let points = mesh.sample_interior(50_000, 7);
    for axis in 0..3 {
        let mean = points.iter().map(|p| p[axis]).sum::<f64>() / 50_000.0;
        assert!((mean - 0.5).abs() < 0.006, "{mean}");
    }
}

#[test]
fn faces_can_be_in_any_direction() {
    let mut faces = CUBE_FACES;
    faces[1].reverse();
    faces[4].reverse();
    assert_same_solid(&Mesh::new(&cube(0.0, 1.0), &faces).unwrap());
}

/// An STL file has 3 new vertices for each triangle, and often some triangles
/// without an area.
#[test]
fn vertices_can_be_repeated_and_triangles_can_be_flat() {
    let corners = cube(0.0, 1.0);
    let mut points: Vec<_> = CUBE_FACES
        .iter()
        .flat_map(|&[a, b, c, d]| [a, b, c, a, c, d])
        .map(|i| corners[i].map(|v| if v == 0.0 && i % 2 == 0 { -0.0 } else { v }))
        .collect();
    // All corners at one place, two at one place, and three on one line: this
    // one fills the gap between a long edge and two short ones.
    points.extend([[0.0; 3], [0.0; 3], [0.0; 3]]);
    points.extend([[0.0; 3], [1.0; 3], [0.0; 3]]);
    let count = points.len();
    let faces: Vec<_> = (0..count / 3)
        .map(|i| [3 * i, 3 * i + 1, 3 * i + 2])
        .collect();
    assert_same_solid(&Mesh::new(&points, &faces).unwrap());

    let mut points = cube(0.0, 1.0);
    points.extend([[1.0, 0.5, 0.0], [1.0, 0.5, 1.0]]);
    let mut faces: Vec<_> = CUBE_FACES[..5].iter().map(|f| f.to_vec()).collect();
    faces.extend([vec![1, 8, 9, 5], vec![8, 3, 7, 9]]);
    faces.extend([vec![1, 3, 8], vec![5, 9, 7]]);
    assert_same_solid(&Mesh::new(&points, &faces).unwrap());
}

#[test]
fn faces_can_be_almost_flat() {
    let mut points = cube(0.0, 1.0);
    points[7][2] = 1.0 - 1e-7;
    assert_same_solid(&Mesh::new(&points, &CUBE_FACES).unwrap());
    points[7][2] = 1.0 - 1e-5;
    assert_eq!(
        Mesh::new(&points, &CUBE_FACES),
        Err(ShapeError::FaceNotFlat(1))
    );
}

#[test]
fn meshes_can_be_huge_tiny_or_far_away() {
    for (low, high) in [
        (-1.7e308, 1.7e308),
        (-1e-300, 1e-300),
        (1e12, 1e12 + 1.0),
        (-1e-3 - 1e6, -1e6),
    ] {
        let points = cube(low, high);
        // The same cube, turned by an eighth of a turn around a vertical line.
        let middle = low / 2.0 + high / 2.0;
        let turned: Vec<_> = points
            .iter()
            .map(|[x, y, z]| {
                let [u, v] = [x, y].map(|v| (v / 2.0 - middle / 2.0) * 0.7);
                [middle + (u - v), middle + (u + v), *z]
            })
            .collect();
        for points in [points, turned] {
            let mesh = Mesh::new(&points, &CUBE_FACES).unwrap();
            mesh.check_interior().unwrap();
            assert_in_box(&mesh, [low; 3], [high; 3]);
            assert_in_box(&Mesh::convex_hull(&points).unwrap(), [low; 3], [high; 3]);
            let halves = mesh.sample_interior(10_000, 7);
            let first = halves.iter().filter(|p| p[2] < middle).count();
            assert!((4_800..=5_200).contains(&first), "{first}");
        }
    }
}

#[test]
fn points_do_not_depend_on_threads_or_on_the_request_for_a_mesh() {
    // Its sides are not along the axes, so some candidates are refused.
    let points = [
        [0.0, 0.0, 0.0],
        [3.0, 1.0, 0.5],
        [1.0, 3.0, 0.7],
        [1.0, 1.0, 0.9],
    ];
    let faces = [[0, 1, 2], [0, 1, 3], [1, 2, 3], [2, 0, 3]];
    let solid = Mesh::new(&points, &faces).unwrap();
    let hull = Mesh::convex_hull(&points).unwrap();
    // The same solid with a smaller one inside. The wall is thin.
    let middle = 1.25;
    let inner = points.map(|p| p.map(|v| middle + (v - middle) * 0.9999));
    let hollow: Vec<_> = points.into_iter().chain(inner).collect();
    let hollow_faces: Vec<_> = (0..8)
        .map(|i| faces[i % 4].map(|c| c + i / 4 * 4))
        .collect();
    let thin = Mesh::new(&hollow, &hollow_faces).unwrap();
    for mesh in [solid, hull, thin] {
        let run = |threads| {
            rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .unwrap()
                .install(|| {
                    (
                        mesh.sample_interior(50_000, 7),
                        mesh.sample_surface(50_000, 7),
                    )
                })
        };
        let long = run(1);
        assert_eq!(long, run(8));
        for n in [1, 16_384, 16_385] {
            assert_eq!(mesh.sample_interior(n, 7), long.0[..n]);
        }
    }
}

#[test]
fn bad_points_for_a_hull_are_refused() {
    let on_line: Vec<_> = (0..10).map(|i| [0.1 * f64::from(i); 3]).collect();
    // A rotated plane, so the points are not exactly in one plane.
    let in_plane: Vec<_> = (0..100)
        .map(|i| {
            let (x, y) = (f64::from(i % 10) / 7.0, f64::from(i / 10) / 7.0);
            [0.8 * x + 5.0, y / 3.0, 0.6 * x + 0.7 * y]
        })
        .collect();
    for points in [
        vec![],
        cube(0.0, 1.0)[..3].to_vec(),
        vec![[1.0; 3]; 10],
        on_line,
        in_plane,
    ] {
        assert_eq!(Mesh::convex_hull(&points), Err(ShapeError::FlatHull));
    }
    let mut points = cube(0.0, 1.0);
    points[2][2] = f64::INFINITY;
    assert_eq!(Mesh::convex_hull(&points), Err(ShapeError::InvalidVertex));
}

#[test]
fn hulls_can_be_almost_flat() {
    for height in [1e-6, 1e-12] {
        let points: Vec<_> = (0..200)
            .map(|i| {
                let [x, y] = [i % 10, i / 10 % 10].map(|v| f64::from(v) / 9.0);
                [x, y, 0.3 + f64::from(i / 100) * height]
            })
            .collect();
        let hull = Mesh::convex_hull(&points).unwrap();
        hull.check_interior().unwrap();
        assert_in_box(&hull, [0.0, 0.0, 0.3], [1.0, 1.0, 0.3 + height]);
        // The large sides have half of the surface each.
        let surface = hull.sample_surface(10_000, 7);
        let low = surface.iter().filter(|p| p[2] < 0.3 + height / 2.0).count();
        assert!((4_700..=5_300).contains(&low), "{low}");
    }
}

#[test]
fn a_hull_keeps_only_its_corners() {
    let mut points = cube(0.0, 1.0);
    points.insert(0, [0.5; 3]);
    points.push([0.5, 0.5, 0.2]);
    points.extend(cube(0.0, 1.0));
    let hull = Mesh::convex_hull(&points).unwrap();
    assert_eq!(hull.vertices(), cube(0.0, 1.0));
    assert_eq!(hull.triangles().len(), 12);
    assert_same_solid(&hull);
}

#[test]
fn small_parts_can_be_far_from_each_other() {
    for size in [1e-3, 1e-9] {
        let points = [cube(0.0, size), cube(1.0, 1.0 + 2.0 * size)].concat();
        let second = CUBE_FACES.map(|face| face.map(|i| i + 8));
        let faces = [CUBE_FACES, second].concat();
        let mesh = Mesh::new(&points, &faces).unwrap();
        mesh.check_interior().unwrap();
        for (points, share) in [
            (mesh.sample_interior(50_000, 7), 1.0 / 9.0),
            (mesh.sample_surface(50_000, 7), 1.0 / 5.0),
        ] {
            let in_first = |p: &&[f64; 3]| p.iter().all(|v| (0.0..=size).contains(v));
            let first = points.iter().filter(in_first).count() as f64;
            assert!((first / 50_000.0 - share).abs() < 0.008, "{first}");
            assert!(points
                .iter()
                .filter(|p| !in_first(p))
                .all(|p| p.iter().all(|v| (1.0..=1.0 + 2.0 * size).contains(v))));
        }
    }
}

type EvenSample = Box<dyn Fn(usize, u64) -> Vec<Vec<f64>> + Sync>;

/// One of each shape, near 0, as closures that give even points.
fn even_samples() -> Vec<(&'static str, EvenSample)> {
    fn add<const D: usize>(
        list: &mut Vec<(&'static str, EvenSample)>,
        name: &'static str,
        shape: impl Shape<D> + Clone + 'static,
    ) {
        let copy = shape.clone();
        let flat = |points: Vec<[f64; D]>| points.iter().map(|p| p.to_vec()).collect();
        list.push((
            name,
            Box::new(move |n, seed| flat(copy.sample_interior_even(n, seed))),
        ));
        list.push((
            name,
            Box::new(move |n, seed| flat(shape.sample_surface_even(n, seed))),
        ));
    }
    let list = &mut Vec::new();
    let corners = [[0.0; 3], [2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.5]];
    let square = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let hole = [[-0.5, -0.5], [0.5, -0.5], [0.0, 0.5]];
    let l_shape = [
        [0.0, 0.0],
        [2.0, 0.0],
        [2.0, 1.0],
        [1.0, 1.0],
        [1.0, 2.0],
        [0.0, 2.0],
    ];
    let points: Vec<_> = [0.0, 1.0]
        .iter()
        .flat_map(|z| l_shape.map(|[x, y]| [x, y + 0.3 * x, z + 0.1 * y]))
        .collect();
    let mut faces = vec![vec![0, 1, 2, 3, 4, 5], vec![6, 7, 8, 9, 10, 11]];
    faces.extend((0..6).map(|i| vec![i, (i + 1) % 6, (i + 1) % 6 + 6, i + 6]));
    add(list, "disk", Disk::new(1.0, [0.0; 2]).unwrap());
    add(
        list,
        "rectangle",
        Rectangle::new([2.0, 0.7], [0.0; 2]).unwrap(),
    );
    add(
        list,
        "triangle",
        Triangle::new([[0.0, 0.0], [2.0, 0.0], [0.5, 1.0]]).unwrap(),
    );
    add(
        list,
        "polygon",
        Polygon::with_holes(&square, &[hole]).unwrap(),
    );
    add(list, "sphere", sphere());
    add(
        list,
        "cuboid",
        Cuboid::new([2.0, 1.0, 0.5], [0.0; 3]).unwrap(),
    );
    add(list, "cylinder", Cylinder::new(1.0, 1.5, [0.0; 3]).unwrap());
    add(list, "cone", Cone::new(1.0, 1.5, [0.0; 3]).unwrap());
    add(list, "capsule", Capsule::new(0.6, 1.0, [0.0; 3]).unwrap());
    add(
        list,
        "ellipsoid",
        Ellipsoid::new([1.3, 0.8, 0.4], [0.0; 3]).unwrap(),
    );
    add(list, "torus", Torus::new(1.0, 0.4, [0.0; 3]).unwrap());
    add(list, "tetrahedron", Tetrahedron::new(corners).unwrap());
    add(
        list,
        "triangle3d",
        Triangle3D::new([corners[1], corners[2], corners[3]]).unwrap(),
    );
    add(list, "hull", Mesh::convex_hull(&corners).unwrap());
    add(list, "mesh", Mesh::new(&points, &faces).unwrap());
    std::mem::take(list)
}

#[test]
fn even_points_do_not_depend_on_threads_or_on_the_request() {
    for (name, sample) in even_samples() {
        let run = |threads| {
            let pool = rayon::ThreadPoolBuilder::new().num_threads(threads);
            pool.build().unwrap().install(|| sample(50_000, 7))
        };
        let long = run(1);
        assert_eq!(long, run(3), "{name}");
        for n in [0, 1, 16_384, 16_385, 40_000] {
            assert_eq!(sample(n, 7), long[..n], "{name}");
        }
        assert_ne!(sample(10, 8), long[..10], "{name}");
    }
}

/// The spread of the means over many seeds, for the function x.
fn spread(means: &[f64]) -> f64 {
    let middle = means.iter().sum::<f64>() / means.len() as f64;
    let squares = means.iter().map(|m| (m - middle).powi(2));
    (squares.sum::<f64>() / means.len() as f64).sqrt()
}

/// Random points would give an error of about size / √n. Here it must be much
/// smaller for each shape, and shrink faster.
#[test]
fn even_points_give_much_better_means() {
    for (name, sample) in even_samples() {
        let error = |n: usize| {
            let mean = |seed| sample(n, seed).iter().map(|p| p[0].exp()).sum::<f64>() / n as f64;
            spread(&(0..32).map(mean).collect::<Vec<_>>())
        };
        let values: Vec<_> = sample(4096, 0).iter().map(|p| p[0].exp()).collect();
        let random = |n: usize| spread(&values) / (n as f64).sqrt();
        assert!(error(4096) < random(4096) / 7.0, "{name}");
    }
}
