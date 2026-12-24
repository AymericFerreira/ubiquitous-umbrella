//! The GPU must give the same points as the CPU, rounded to f32.
//!
//! Without a GPU, these tests say so and pass. Set `UMBRELLA_REQUIRE_GPU=1`
//! to make them fail instead. Run with `--nocapture` to see the differences.

use std::sync::OnceLock;

use ubiquitous_umbrella::{Cuboid, Cylinder, Disk, Rectangle, Shape, Sphere, Triangle, BLOCK};
use ubiquitous_umbrella_gpu::{Error, Gpu, GpuShape};

/// Allowed error of the point relative to the center, in units of
/// `f32::EPSILON` times the size of the shape.
///
/// Each f32 operation can be wrong by half a unit. The longest chain is the
/// cube root, two products, the ring, the sine and the final sum.
const TOLERANCE: f64 = 4.0;

fn gpu() -> Option<&'static Gpu> {
    static GPU: OnceLock<Option<Gpu>> = OnceLock::new();
    GPU.get_or_init(|| match Gpu::new() {
        Ok(gpu) => {
            println!("GPU: {}", gpu.device().adapter_info().name);
            Some(gpu)
        }
        Err(Error::NoGpu(why)) if std::env::var_os("UMBRELLA_REQUIRE_GPU").is_none() => {
            println!("SKIPPED, no GPU: {why}");
            None
        }
        Err(e) => panic!("{e}"),
    })
    .as_ref()
}

/// Returns the largest difference in one coordinate. It fails when a
/// difference is above `TOLERANCE` steps of `f32::EPSILON * size`, plus the
/// half step that writing the coordinate as f32 costs.
fn compare<const D: usize>(gpu: &[[f32; D]], cpu: &[[f64; D]], size: f64) -> Result<f64, String> {
    if gpu.len() != cpu.len() {
        return Err(format!("{} points, not {}", gpu.len(), cpu.len()));
    }
    let unit = f64::from(f32::EPSILON);
    let mut largest = 0.0f64;
    for (i, (g, c)) in gpu.iter().zip(cpu).enumerate() {
        for axis in 0..D {
            let difference = (f64::from(g[axis]) - c[axis]).abs();
            let allowed = unit * (TOLERANCE * size + 0.5 * c[axis].abs());
            if difference.is_nan() || difference > allowed {
                return Err(format!("point {i}: GPU {g:?}, CPU {c:?}"));
            }
            largest = largest.max(difference);
        }
    }
    Ok(largest)
}

/// `size` is the largest distance between two points of the shape, or less.
fn check<const D: usize>(name: &str, shape: &impl GpuShape<D>, size: f64) {
    let Some(gpu) = gpu() else { return };
    let requests = [
        (0, 1),
        (1, 1),
        (16_384, 2),
        (16_385, 2),
        // One row of workgroups, and one point more.
        (524_288, 3),
        (524_289, 3),
        (100_000, 0),
        (100_000, (1 << 32) + 7),
        (100_000, u64::MAX),
        (3_000_001, 42),
    ];
    let mut largest = [0.0f64; 2];
    for (n, seed) in requests {
        let inside = gpu.sample_interior(shape, n, seed).unwrap();
        let on_surface = gpu.sample_surface(shape, n, seed).unwrap();
        let pairs = [
            (inside, shape.sample_interior(n, seed)),
            (on_surface, shape.sample_surface(n, seed)),
        ];
        for (i, (points, cpu)) in pairs.into_iter().enumerate() {
            let error = compare(&gpu.read(&points).unwrap(), &cpu, size)
                .unwrap_or_else(|e| panic!("{name}, kind {i}, n {n}, seed {seed}: {e}"));
            largest[i] = largest[i].max(error);
        }
    }
    println!(
        "{name}: largest difference {:.2e} interior, {:.2e} surface",
        largest[0], largest[1]
    );
}

#[test]
fn disk() {
    check("disk", &Disk::new(2.0, [0.0; 2]).unwrap(), 2.0);
    check("far disk", &Disk::new(0.3, [1000.1, -7.7]).unwrap(), 0.3);
}

#[test]
fn rectangle() {
    let shape = Rectangle::new([3.3, 0.7], [0.0; 2]).unwrap();
    check("rectangle", &shape, 3.3);
    let shape = Rectangle::new([0.1, 5.0], [-20.3, 1e6 + 0.1]).unwrap();
    check("far rectangle", &shape, 5.0);
}

#[test]
fn triangle() {
    let shape = Triangle::new([[0.0, 0.0], [1.0, 0.1], [0.3, 0.9]]).unwrap();
    check("triangle", &shape, 1.0);
    let shape = Triangle::new([[100.1, 7.0], [100.2, 9.3], [97.4, 7.1]]).unwrap();
    check("far triangle", &shape, 3.5);
}

#[test]
fn sphere() {
    check("sphere", &Sphere::new(1.0, [0.0; 3]).unwrap(), 1.0);
    let shape = Sphere::new(0.7, [1.1, -2000.2, 30.3]).unwrap();
    check("far sphere", &shape, 0.7);
}

#[test]
fn cuboid() {
    let shape = Cuboid::new([1.0, 2.2, 3.3], [0.0; 3]).unwrap();
    check("cuboid", &shape, 3.3);
    let shape = Cuboid::new([0.01, 5.0, 0.3], [10.1, 500.5, -3.3]).unwrap();
    check("far cuboid", &shape, 5.0);
}

#[test]
fn cylinder() {
    let shape = Cylinder::new(1.5, 0.4, [0.0; 3]).unwrap();
    check("cylinder", &shape, 1.5);
    let shape = Cylinder::new(0.2, 6.0, [-9.9, 80.8, 700.7]).unwrap();
    check("far cylinder", &shape, 6.0);
}

/// Skipping blocks must give the later points of one long request.
#[test]
fn first_block_skips_points() {
    let Some(gpu) = gpu() else { return };
    let sphere = Sphere::new(1.0, [0.0; 3]).unwrap();
    let (n, seed) = (3 * BLOCK + 5, 7);
    let inside = sphere.sample_interior(n, seed);
    let on_surface = sphere.sample_surface(n, seed);
    for first in 0..4 {
        let points = gpu.allocate(n - first * BLOCK).unwrap();
        gpu.fill_interior_from(&sphere, &points, seed, first as u64)
            .unwrap();
        let made = gpu.read(&points).unwrap();
        compare(&made, &inside[first * BLOCK..], 1.0).unwrap();
        gpu.fill_surface_from(&sphere, &points, seed, first as u64)
            .unwrap();
        let made = gpu.read(&points).unwrap();
        compare(&made, &on_surface[first * BLOCK..], 1.0).unwrap();
    }
}

/// The number of a block has 64 bits, but the GPU adds two 32-bit halves.
#[test]
fn first_block_can_be_above_32_bits() {
    let Some(gpu) = gpu() else { return };
    let sphere = Sphere::new(1.0, [0.0; 3]).unwrap();
    let make = |n, first| {
        let points = gpu.allocate(n).unwrap();
        gpu.fill_surface_from(&sphere, &points, 7, first).unwrap();
        gpu.read(&points).unwrap()
    };
    // The first request crosses 2^32 in the shader, the second one does not.
    let limit = 1 << 32;
    let crossing = make(3 * BLOCK, limit - 1);
    assert_eq!(crossing[BLOCK..], make(2 * BLOCK, limit));
    assert_ne!(crossing[BLOCK..2 * BLOCK], make(BLOCK, 0));

    let points = gpu.allocate::<3>(10).unwrap();
    let end = gpu.fill_interior_from(&sphere, &points, 7, 1 << 63);
    assert_eq!(end, Err(Error::EndOfStream));
}

/// A choice made on rounded numbers is wrong about once in 2^25 points. Then
/// the point is on another side, or mirrored in the triangle. The other tests
/// are too short to see it.
#[test]
#[ignore = "slow, and needs 2 GB of memory: run it with --release"]
fn choices_are_exact() {
    let Some(gpu) = gpu() else { return };
    const N: usize = 50_000_000;
    let triangle = Triangle::new([[0.0, 0.0], [1.0, 0.1], [0.3, 0.9]]).unwrap();
    let cuboid = Cuboid::new([1.0, 2.2, 3.3], [0.0; 3]).unwrap();
    for seed in 0..4 {
        let points = gpu.sample_interior(&triangle, N, seed).unwrap();
        let cpu = triangle.sample_interior(N, seed);
        let a = compare(&gpu.read(&points).unwrap(), &cpu, 1.0).unwrap();
        let points = gpu.sample_surface(&cuboid, N, seed).unwrap();
        let cpu = cuboid.sample_surface(N, seed);
        let b = compare(&gpu.read(&points).unwrap(), &cpu, 3.3).unwrap();
        println!("largest difference {a:.2e} triangle, {b:.2e} cuboid");
    }
}

/// The other tests prove nothing if the comparison accepts wrong points.
#[test]
fn comparison_notices_wrong_points() {
    let Some(gpu) = gpu() else { return };
    let sphere = Sphere::new(1.0, [0.0; 3]).unwrap();
    let points = gpu.sample_interior(&sphere, 20_000, 7).unwrap();
    let points = gpu.read(&points).unwrap();
    let cpu = |sphere: Sphere, seed| sphere.sample_interior(20_000, seed);
    assert!(compare(&points, &cpu(sphere, 7), 1.0).is_ok());

    assert!(compare(&points, &cpu(sphere, 8), 1.0).is_err());
    // Only the high half of the seed is different.
    assert!(compare(&points, &cpu(sphere, 7 + (1 << 32)), 1.0).is_err());
    assert!(compare(&points, &sphere.sample_surface(20_000, 7), 1.0).is_err());
    assert!(compare(&points[1..], &cpu(sphere, 7)[..19_999], 1.0).is_err());
    // A shift of one part in a million.
    let shifted = Sphere::new(1.0, [1e-6, 0.0, 0.0]).unwrap();
    assert!(compare(&points, &cpu(shifted, 7), 1.0).is_err());
    let mut broken = points.clone();
    broken[19_999][2] = f32::NAN;
    assert!(compare(&broken, &cpu(sphere, 7), 1.0).is_err());
}
