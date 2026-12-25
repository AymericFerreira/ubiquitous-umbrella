use ubiquitous_umbrella::{
    Capsule, Cone, Cuboid, Cylinder, Disk, Ellipsoid, Polygon, Rectangle, Shape, ShapeError,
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
