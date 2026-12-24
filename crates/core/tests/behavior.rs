use ubiquitous_umbrella::{Cuboid, Cylinder, Disk, Rectangle, Shape, ShapeError, Sphere, Triangle};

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
