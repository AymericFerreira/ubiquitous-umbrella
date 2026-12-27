//! The GPU must give the same points as the CPU, rounded to f32.
//!
//! Without a GPU, these tests say so and pass. Set `UMBRELLA_REQUIRE_GPU=1`
//! to make them fail instead. Run with `--nocapture` to see the differences.

use std::{
    f64::consts::TAU,
    sync::{Arc, Mutex, PoisonError, Weak},
};

use rand_chacha::{
    rand_core::{Rng, SeedableRng},
    ChaCha8Rng,
};
use ubiquitous_umbrella::{
    Capsule, Cone, Cuboid, Cylinder, Disk, Ellipsoid, Polygon, Rectangle, Shape, Sphere,
    Tetrahedron, Torus, Triangle, Triangle3D, BLOCK,
};
use ubiquitous_umbrella_gpu::{Error, Gpu, GpuShape};

/// Allowed error of the point relative to the center, in units of
/// `f32::EPSILON` times the size of the shape.
///
/// Each f32 operation can be wrong by half a unit. The longest chain is the
/// cube root, two products, the ring, the sine and the final sum.
const TOLERANCE: f64 = 4.0;

/// One GPU for the tests that run at the same time.
///
/// The last test drops it. A GPU in a plain `static` is never dropped, and then
/// the NVIDIA driver can crash at the end of the program: it may still compile
/// shaders in its own thread.
fn gpu() -> Option<Arc<Gpu>> {
    static SHARED: Mutex<Weak<Gpu>> = Mutex::new(Weak::new());
    let mut shared = SHARED.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(gpu) = shared.upgrade() {
        return Some(gpu);
    }
    match Gpu::new() {
        Ok(gpu) => {
            println!("GPU: {}", gpu.device().adapter_info().name);
            let gpu = Arc::new(gpu);
            *shared = Arc::downgrade(&gpu);
            Some(gpu)
        }
        Err(Error::NoGpu(why)) if std::env::var_os("UMBRELLA_REQUIRE_GPU").is_none() => {
            println!("SKIPPED, no GPU: {why}");
            None
        }
        Err(e) => panic!("{e}"),
    }
}

/// Tells if all the coordinates are right. A difference may be `TOLERANCE`
/// steps of `f32::EPSILON * size`, plus the half step that writing the
/// coordinate as f32 costs.
fn is_close<const D: usize>(gpu: &[f32; D], cpu: &[f64; D], size: f64) -> bool {
    (0..D).all(|axis| {
        let allowed = f64::from(f32::EPSILON) * (TOLERANCE * size + 0.5 * cpu[axis].abs());
        (f64::from(gpu[axis]) - cpu[axis]).abs() <= allowed
    })
}

/// Returns the largest difference in one coordinate. It fails when a point is
/// not close.
fn compare<const D: usize>(gpu: &[[f32; D]], cpu: &[[f64; D]], size: f64) -> Result<f64, String> {
    compare_or(gpu, cpu, size, |_| Vec::new()).map(|(largest, _)| largest)
}

/// Like `compare`, for a shape with choices that are not exact. `others(i)`
/// gives the other right places of point `i`, when a choice was almost equal.
/// Also returns how many points are at such a place.
fn compare_or<const D: usize>(
    gpu: &[[f32; D]],
    cpu: &[[f64; D]],
    size: f64,
    others: impl Fn(usize) -> Vec<[f64; D]>,
) -> Result<(f64, usize), String> {
    if gpu.len() != cpu.len() {
        return Err(format!("{} points, not {}", gpu.len(), cpu.len()));
    }
    let (mut largest, mut changed) = (0.0f64, 0);
    for (i, (g, c)) in gpu.iter().zip(cpu).enumerate() {
        if !is_close(g, c, size) {
            if !others(i).iter().any(|other| is_close(g, other, size)) {
                return Err(format!("point {i}: GPU {g:?}, CPU {c:?}"));
            }
            changed += 1;
            continue;
        }
        for axis in 0..D {
            largest = largest.max((f64::from(g[axis]) - c[axis]).abs());
        }
    }
    Ok((largest, changed))
}

/// A choice is almost equal when its two sides are closer than this. The f32
/// side has a few roundings.
const MARGIN: f64 = 4.0 * f32::EPSILON as f64;

/// The numbers of the random stream of a point, from 0 to 1, after the first
/// `used` ones. This does not use the code of the crates that are tested.
fn numbers(seed: u64, surface: bool, point: usize, used: u128) -> impl FnMut() -> f64 {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    rng.set_stream((point / BLOCK) as u64 + if surface { 1 << 63 } else { 0 });
    rng.set_word_pos(2 * used);
    move || (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64
}
/// `size` is the largest distance between two points of the shape, or less.
fn check<const D: usize>(name: &str, shape: &impl GpuShape<D>, size: f64) {
    check_or(name, shape, size, |_, _, _| Vec::new());
}

/// Like `check`. See `compare_or` for `others`, which also gets the seed and
/// true for the surface.
fn check_or<const D: usize>(
    name: &str,
    shape: &impl GpuShape<D>,
    size: f64,
    others: impl Fn(u64, bool, usize) -> Vec<[f64; D]>,
) {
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
    let (mut points_made, mut changed) = (0, 0);
    for (n, seed) in requests {
        let inside = gpu.sample_interior(shape, n, seed).unwrap();
        let on_surface = gpu.sample_surface(shape, n, seed).unwrap();
        let pairs = [
            (inside, shape.sample_interior(n, seed)),
            (on_surface, shape.sample_surface(n, seed)),
        ];
        for (i, (points, cpu)) in pairs.into_iter().enumerate() {
            let points = gpu.read(&points).unwrap();
            let (error, others) = compare_or(&points, &cpu, size, |p| others(seed, i == 1, p))
                .unwrap_or_else(|e| panic!("{name}, kind {i}, n {n}, seed {seed}: {e}"));
            largest[i] = largest[i].max(error);
            points_made += n;
            changed += others;
        }
    }
    println!(
        "{name}: largest difference {:.2} interior, {:.2} surface, in EPSILON * size. \
        {changed} of {points_made} points at another right place",
        largest[0] / size / f64::from(f32::EPSILON),
        largest[1] / size / f64::from(f32::EPSILON),
    );
    check_changed(changed, points_made);
}

/// About `MARGIN` of all the points have a choice that is almost equal. So
/// more changes than that would be an error in the shader.
fn check_changed(changed: usize, points: usize) {
    let limit = 3.0 + points as f64 * MARGIN;
    assert!((changed as f64) < limit, "{changed} of {points} changed");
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

#[test]
fn triangle3d() {
    let shape = Triangle3D::new([[0.0; 3], [4.0, 0.0, 1.0], [1.0, 3.0, 2.0]]).unwrap();
    check("triangle in 3D", &shape, 4.0);
    let vertices = [
        [100.1, 7.0, -900.3],
        [100.2, 9.3, -900.1],
        [97.4, 7.1, -901.0],
    ];
    let shape = Triangle3D::new(vertices).unwrap();
    check("far triangle in 3D", &shape, 3.5);
}

#[test]
fn tetrahedron() {
    let vertices = [[0.0; 3], [4.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 1.0]];
    check("tetrahedron", &Tetrahedron::new(vertices).unwrap(), 4.0);
    // All the faces have another area, and no edge is along an axis.
    let vertices = [
        [-70.3, 5000.1, 1.1],
        [-70.9, 5002.3, 1.4],
        [-68.2, 5000.7, 0.2],
        [-69.9, 5000.4, 3.3],
    ];
    check("far tetrahedron", &Tetrahedron::new(vertices).unwrap(), 3.5);
}

#[test]
fn cone() {
    check("cone", &Cone::new(1.0, 2.0, [0.0; 3]).unwrap(), 2.0);
    let shape = Cone::new(3.0, 0.2, [-9.9, 80.8, 700.7]).unwrap();
    check("far cone", &shape, 3.0);
}

#[test]
fn capsule() {
    check("capsule", &Capsule::new(1.0, 3.0, [0.0; 3]).unwrap(), 3.0);
    let shape = Capsule::new(2.0, 0.1, [5000.5, -1.1, 3.3]).unwrap();
    check("far capsule", &shape, 2.0);
}

/// The mirror place of a point, if its choice was almost equal.
fn mirror(
    (major, minor): (f64, f64),
    center: [f64; 3],
) -> impl Fn(u64, bool, usize) -> Vec<[f64; 3]> {
    move |seed, surface, point| {
        let used = point % BLOCK * if surface { 3 } else { 4 };
        let mut next = numbers(seed, surface, point, used as u128);
        let r = if surface {
            minor
        } else {
            minor * next().sqrt()
        };
        let (up, out) = (TAU * next()).sin_cos();
        let (choice, limit) = (2.0 * next() - 1.0, r * out / major);
        if (choice - limit).abs() > MARGIN {
            return Vec::new();
        }
        // The CPU goes to the mirror place when choice >= limit.
        let out = if choice >= limit { r * out } else { -r * out };
        let (sin, cos) = (TAU * next()).sin_cos();
        vec![[
            center[0] + (major + out) * cos,
            center[1] + (major + out) * sin,
            center[2] + r * up,
        ]]
    }
}

#[test]
fn torus() {
    let (radii, center) = ((1.5, 1.0), [0.0; 3]);
    let shape = Torus::new(radii.0, radii.1, center).unwrap();
    check_or("torus", &shape, 2.5, mirror(radii, center));
    let (radii, center) = ((0.7, 0.7), [-9.9, 80.8, 700.7]);
    let shape = Torus::new(radii.0, radii.1, center).unwrap();
    check_or("far torus", &shape, 1.4, mirror(radii, center));
    let radii = (100.0, 0.01);
    let shape = Torus::new(radii.0, radii.1, [0.0; 3]).unwrap();
    check_or("thin torus", &shape, 100.0, mirror(radii, [0.0; 3]));
}

/// The other places that a point on an ellipsoid can have, because it met a
/// choice that was almost equal.
fn later_candidates(radii: [f64; 3], seed: u64, point: usize) -> Vec<[f64; 3]> {
    let used = (point % BLOCK * 4) as u128;
    let mut first = numbers(seed, true, point, used);
    // The other candidates start at block (used + 4) * 2^32 of ChaCha, and a
    // block has 8 numbers.
    let mut others = numbers(seed, true, point, ((used + 4) * 8) << 32);
    let mut places = Vec::new();
    let mut next = ellipsoid_candidate(radii, &mut first);
    loop {
        let (place, margin) = next;
        if margin > -MARGIN {
            places.push(place);
        }
        if margin > MARGIN {
            return places;
        }
        next = ellipsoid_candidate(radii, &mut others);
    }
}

/// Returns a point of the surface. It stays when the second value is above 0.
fn ellipsoid_candidate(radii: [f64; 3], next: &mut impl FnMut() -> f64) -> ([f64; 3], f64) {
    let smallest = radii.iter().fold(f64::MAX, |m, r| m.min(*r));
    let squares = radii.map(|r| (smallest / r).powi(2));
    let least = squares.iter().fold(f64::MAX, |m, v| m.min(*v));
    let mean = squares.iter().sum::<f64>() / 3.0;
    // The parts of the law: a constant, x², y², then z².
    let parts = [
        mean + least,
        (squares[0] - least) / 3.0,
        (squares[1] - least) / 3.0,
    ];
    let mut left = next() * 2.0 * mean;
    let law = parts.iter().position(|part| {
        left -= part;
        left < 0.0
    });
    let level = 2.0 * next() - 1.0;
    let (sin, cos) = (TAU * next()).sin_cos();
    let height = if law == Some(0) { level } else { level.cbrt() };
    let ring = (1.0 - height * height).sqrt();
    let mut unit = [ring * cos, ring * sin, height];
    // Turn the axis z to x or to y.
    unit.rotate_right(law.unwrap_or(0));
    let square: f64 = (0..3).map(|i| unit[i] * unit[i] * squares[i]).sum();
    let chance = 2.0 * (square * mean).sqrt() / (square + mean);
    ([0, 1, 2].map(|i| radii[i] * unit[i]), chance - next())
}

#[test]
fn ellipsoid() {
    for (name, radii) in [
        ("ellipsoid", [4.0, 1.0, 1.0]),
        ("ellipsoid with 3 radii", [0.5, 2.0, 1.0]),
        ("round ellipsoid", [1.0; 3]),
        ("flat ellipsoid", [3.0, 2.0, 0.01]),
        ("needle", [0.03, 5.0, 0.01]),
    ] {
        let shape = Ellipsoid::new(radii, [0.0; 3]).unwrap();
        let size = radii.iter().fold(0.0f64, |m, r| m.max(*r));
        check_or(name, &shape, size, |seed, surface, point| {
            assert!(surface, "the interior has no choice");
            later_candidates(radii, seed, point)
        });
    }
    let (radii, center) = ([4.0, 0.3, 1.0], [-9.9, 80.8, 700.7]);
    let shape = Ellipsoid::new(radii, center).unwrap();
    check_or("far ellipsoid", &shape, 4.0, |seed, _, point| {
        let places = later_candidates(radii, seed, point);
        let moved = places.iter().map(|p| [0, 1, 2].map(|i| p[i] + center[i]));
        moved.collect()
    });
}

/// The test of almost equal choices needs a right copy of the method.
#[test]
fn the_copy_of_the_ellipsoid_method_is_right() {
    let radii = [4.0, 0.3, 1.0];
    let points = Ellipsoid::new(radii, [0.0; 3])
        .unwrap()
        .sample_surface(50_000, 9);
    for (i, point) in points.iter().enumerate() {
        let place = later_candidates(radii, 9, i)[0];
        assert!((0..3).all(|axis| (place[axis] - point[axis]).abs() < 1e-7));
    }
}

/// A star with uneven points. Its center is at `center`.
fn star(vertices: usize, center: [f64; 2]) -> Polygon {
    let corners: Vec<_> = (0..vertices)
        .map(|i| {
            let (sin, cos) = (TAU * i as f64 / vertices as f64).sin_cos();
            let r = if i % 2 == 0 {
                1.0
            } else {
                0.2 + 0.6 * (i % 7) as f64 / 7.0
            };
            [center[0] + r * cos, center[1] + r * sin]
        })
        .collect();
    Polygon::new(&corners).unwrap()
}

#[test]
fn polygon() {
    let crown = [[0.0, 0.0], [6.0, 0.0], [6.0, 3.0], [3.0, 0.6], [0.0, 3.0]];
    check("polygon", &Polygon::new(&crown).unwrap(), 6.0);
    let square = |x: f64, y: f64| [[x, y], [x + 1.0, y], [x + 1.0, y + 1.0], [x, y + 1.0]];
    let outline = [[0.0, 0.0], [5.0, 0.0], [5.0, 5.0], [0.0, 5.0]];
    let holes = [square(1.0, 1.0), square(3.0, 2.5)];
    let with_holes = Polygon::with_holes(&outline, &holes).unwrap();
    check("polygon with holes", &with_holes, 6.0);
    let single = [[0.0, 0.0], [0.3, 0.9], [1.0, 0.1]];
    check(
        "polygon with 3 vertices",
        &Polygon::new(&single).unwrap(),
        1.0,
    );
    for vertices in [4, 7, 8, 9, 100] {
        check(
            &format!("star with {vertices}"),
            &star(vertices, [0.0; 2]),
            2.0,
        );
    }
    check("far star", &star(5000, [-300.3, 7000.7]), 2.0);
}

/// Skipping blocks must give the later points of one long request.
fn check_first_block<const D: usize>(shape: &impl GpuShape<D>, size: f64) {
    let Some(gpu) = gpu() else { return };
    let (n, seed) = (3 * BLOCK + 5, 7);
    let inside = shape.sample_interior(n, seed);
    let on_surface = shape.sample_surface(n, seed);
    for first in 0..4 {
        let points = gpu.allocate(n - first * BLOCK).unwrap();
        gpu.fill_interior_from(shape, &points, seed, first as u64)
            .unwrap();
        let made = gpu.read(&points).unwrap();
        compare(&made, &inside[first * BLOCK..], size).unwrap();
        gpu.fill_surface_from(shape, &points, seed, first as u64)
            .unwrap();
        let made = gpu.read(&points).unwrap();
        compare(&made, &on_surface[first * BLOCK..], size).unwrap();
    }
}

#[test]
fn first_block_skips_points() {
    check_first_block(&Disk::new(1.0, [0.0; 2]).unwrap(), 1.0);
    check_first_block(&Rectangle::new([4.0, 1.0], [0.0; 2]).unwrap(), 2.0);
    let vertices = [[-2.0, -1.0], [2.0, -1.0], [-1.5, 1.0]];
    check_first_block(&Triangle::new(vertices).unwrap(), 2.0);
    check_first_block(&Sphere::new(1.0, [0.0; 3]).unwrap(), 1.0);
    check_first_block(&Cuboid::new([4.0, 2.0, 0.6], [0.0; 3]).unwrap(), 2.0);
    check_first_block(&Cylinder::new(1.0, 3.0, [0.0; 3]).unwrap(), 1.5);
    let vertices = [[0.0; 3], [4.0, 0.0, 1.0], [1.0, 3.0, 2.0]];
    check_first_block(&Triangle3D::new(vertices).unwrap(), 4.0);
    let vertices = [[0.0; 3], [4.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 1.0]];
    check_first_block(&Tetrahedron::new(vertices).unwrap(), 4.0);
    check_first_block(&Cone::new(1.0, 2.0, [0.0; 3]).unwrap(), 2.0);
    check_first_block(&Capsule::new(1.0, 3.0, [0.0; 3]).unwrap(), 3.0);
    check_first_block(&Torus::new(1.5, 1.0, [0.0; 3]).unwrap(), 2.5);
    check_first_block(&Ellipsoid::new([4.0, 2.0, 1.0], [0.0; 3]).unwrap(), 4.0);
    check_first_block(&star(100, [0.0; 2]), 2.0);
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

/// Long enough to see choices that are almost equal, and to count them.
#[test]
#[ignore = "slow, and needs 2 GB of memory: run it with --release"]
fn almost_equal_choices_are_rare() {
    let Some(gpu) = gpu() else { return };
    const N: usize = 50_000_000;
    let radii = (1.5, 1.0);
    let torus = Torus::new(radii.0, radii.1, [0.0; 3]).unwrap();
    let mut changed = 0;
    for seed in 0..4 {
        let points = gpu.sample_surface(&torus, N, seed).unwrap();
        let points = gpu.read(&points).unwrap();
        let others = |i| mirror(radii, [0.0; 3])(seed, true, i);
        let cpu = torus.sample_surface(N, seed);
        changed += compare_or(&points, &cpu, 2.5, others).unwrap().1;
    }
    println!("torus: {changed} of {} points at the mirror place", 4 * N);
    check_changed(changed, 4 * N);

    let radii = [4.0, 2.0, 1.0];
    let ellipsoid = Ellipsoid::new(radii, [0.0; 3]).unwrap();
    let mut changed = 0;
    for seed in 0..4 {
        let points = gpu.sample_surface(&ellipsoid, N, seed).unwrap();
        let points = gpu.read(&points).unwrap();
        let others = |i| later_candidates(radii, seed, i);
        let cpu = ellipsoid.sample_surface(N, seed);
        changed += compare_or(&points, &cpu, 4.0, others).unwrap().1;
    }
    println!("ellipsoid: {changed} of {} points at another place", 4 * N);
    check_changed(changed, 4 * N);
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
