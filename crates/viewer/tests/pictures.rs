//! Checks the pictures without a window.
//!
//! Without a GPU, these tests say so and pass. Set `UMBRELLA_REQUIRE_GPU=1`
//! to make them fail instead.

use std::{
    ops::{Deref, DerefMut},
    sync::{Mutex, MutexGuard, PoisonError},
};

use ubiquitous_umbrella::{Cylinder, Shape, BLOCK};
use umbrella_viewer::{
    camera::Camera,
    render::{Draw, Error, Mode, Renderer, Scene, Text},
    shape::ShapeName,
};

/// Odd, so the middle of the shape is in the middle of a pixel.
const SIZE: [u32; 2] = [641, 401];
const POINTS: u64 = 60 * BLOCK as u64;

/// The renderer, for one test at a time. It is dropped after each test,
/// because the NVIDIA driver can crash when a program ends with a GPU in use.
struct Turn {
    renderer: Renderer,
    _turn: MutexGuard<'static, ()>,
}

impl Deref for Turn {
    type Target = Renderer;

    fn deref(&self) -> &Renderer {
        &self.renderer
    }
}

impl DerefMut for Turn {
    fn deref_mut(&mut self) -> &mut Renderer {
        &mut self.renderer
    }
}

fn renderer() -> Option<Turn> {
    static TURN: Mutex<()> = Mutex::new(());
    let turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    match Renderer::offscreen() {
        Ok(renderer) => Some(Turn {
            renderer,
            _turn: turn,
        }),
        Err(Error::Gpu(ubiquitous_umbrella_gpu::Error::NoGpu(why)))
            if std::env::var_os("UMBRELLA_REQUIRE_GPU").is_none() =>
        {
            println!("SKIPPED, no GPU: {why}");
            None
        }
        Err(e) => panic!("{e}"),
    }
}

fn scene(shape: ShapeName, mode: Mode, draw: Draw) -> Scene {
    Scene {
        shape,
        surface: false,
        mode,
        draw,
        points: POINTS,
        seed: 5,
        slice: false,
        camera: Camera::usual(shape, false),
        point_size: Some(1),
        log: false,
    }
}

/// Draws one frame and returns the points per pixel.
fn counts(renderer: &mut Renderer, scene: &Scene, advance: bool) -> Vec<u64> {
    let target = renderer.new_target(SIZE);
    let view = target.create_view(&Default::default());
    renderer
        .render(scene, &view, SIZE, &Text::default(), advance)
        .unwrap();
    renderer.read_totals().unwrap()
}

/// Points that are on another pixel.
fn moved(a: &[u64], b: &[u64]) -> u64 {
    a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).sum::<u64>() / 2
}

#[test]
fn every_shape_is_complete_and_in_the_middle() {
    let Some(mut renderer) = renderer() else {
        return;
    };
    for &shape in ShapeName::all() {
        for surface in [false, true] {
            let mut pictures = Vec::new();
            for draw in [Draw::Direct, Draw::Compute, Draw::Raster] {
                let scene = Scene {
                    surface,
                    ..scene(shape, Mode::Stored, draw)
                };
                let counts = counts(&mut renderer, &scene, true);
                let name = format!("{shape:?}, surface {surface}, {draw:?}");
                // The usual view shows the whole shape, so no point is lost.
                assert_eq!(counts.iter().sum::<u64>(), POINTS, "{name}");
                check_place(&counts, &scene, &name);
                pictures.push(counts);
            }
            // The shaders do the same work. But the raster hardware rounds
            // places to 1/256 of a pixel, so about 1 in 256 points near the
            // edge of a pixel can go to the next one.
            for (other, limit) in [(&pictures[1], POINTS / 1000), (&pictures[2], POINTS / 128)] {
                let moved = moved(&pictures[0], other);
                assert!(moved < limit, "{shape:?} {surface}: {moved} points moved");
            }
        }
    }
}

/// The points must fill the box where the CPU sees the outline of the shape.
fn check_place(counts: &[u64], scene: &Scene, name: &str) {
    let width = SIZE[0] as usize;
    let rows = scene.camera.rows(scene.shape, SIZE);
    let outline = scene.shape.outline();
    // The first pixel, and the pixel after the last one.
    let mut free = Vec::new();
    for axis in 0..2 {
        let side = f64::from(SIZE[axis]);
        let expected = outline.iter().map(|p| {
            let [place, depth] = [rows[axis], rows[2]].map(|r| {
                let r = r.map(f64::from);
                r[0] * p.x + r[1] * p.y + r[2] * p.z + r[3]
            });
            let place = if axis == 0 { place } else { -place };
            (place / depth * 0.5 + 0.5) * side
        });
        let (from, to) = expected.fold((side, 0.0f64), |(a, b), v| (a.min(v), b.max(v)));
        let filled = counts.iter().enumerate().filter(|(_, count)| **count > 0);
        let places = filled.map(|(i, _)| if axis == 0 { i % width } else { i / width } as f64);
        let (low, high) = places.fold((side, 0.0f64), |(a, b), v| (a.min(v), b.max(v + 1.0)));
        // The outline has few points, so a curve can be a bit larger. A corner
        // of an interior has few points, so it can look cut.
        let missing = if scene.surface { 8.0 } else { 30.0 };
        for gap in [low - from, to - high] {
            assert!((-3.0..missing).contains(&gap), "{name}: {gap} pixels");
        }
        free.extend([from, side - to]);
        // Perspective makes the near side larger, so this is not for solids.
        if scene.shape.is_2d() {
            let uneven = (from - (side - to)).abs();
            assert!(uneven < 1.0, "{name}: {uneven} pixels");
        }
    }
    // All the shape is visible, and it is as large as the margin allows.
    let least = free.iter().fold(f64::MAX, |m, v| m.min(*v));
    assert!((5.0..40.0).contains(&least), "{name}: {least} pixels free");
}

/// The CPU places its own points, in f64, on the same pixels.
#[test]
fn the_picture_matches_the_cpu() {
    let Some(mut renderer) = renderer() else {
        return;
    };
    let mut scene = Scene {
        surface: true,
        ..scene(ShapeName::Cylinder, Mode::Stored, Draw::Compute)
    };
    scene.camera.zoom_by(1.7);
    scene.camera.turn([30.0, -20.0].into());
    let picture = counts(&mut renderer, &scene, true);

    let rows = scene.camera.rows(scene.shape, SIZE);
    let mut expected = vec![0; picture.len()];
    let shape = Cylinder::new(1.0, 3.0, [0.0; 3]).unwrap();
    for [x, y, z] in shape.sample_surface(POINTS as usize, scene.seed) {
        let [right, up, depth] = rows.map(|r| {
            let r = r.map(f64::from);
            r[0] * x + r[1] * y + r[2] * z + r[3]
        });
        let place = [right / depth, -up / depth];
        if place.iter().all(|p| p.abs() < 1.0) {
            let [column, row] =
                [0, 1].map(|i| ((place[i] * 0.5 + 0.5) * f64::from(SIZE[i])) as usize);
            expected[row * SIZE[0] as usize + column] += 1;
        }
    }
    let seen: u64 = expected.iter().sum();
    assert!(seen < POINTS, "the zoom must hide some points");
    assert!(picture.iter().sum::<u64>().abs_diff(seen) < POINTS / 10_000);
    let moved = moved(&picture, &expected);
    assert!(moved < POINTS / 1000, "{moved} points moved");
}

#[test]
fn a_disk_is_even() {
    let Some(mut renderer) = renderer() else {
        return;
    };
    let scene = Scene {
        points: 50_000_000,
        ..scene(ShapeName::Disk, Mode::Live, Draw::Direct)
    };
    let counts = counts(&mut renderer, &scene, true);
    let rows = scene.camera.rows(scene.shape, SIZE);
    // Pixels per unit of length. All the disk is at the same depth.
    let scale = f64::from(rows[1][1] / rows[2][3] * SIZE[1] as f32 / 2.0);
    let mean = scene.points as f64 / (std::f64::consts::PI * scale * scale);
    let (mut sum, mut pixels) = (0.0, 0.0);
    for (i, count) in counts.iter().enumerate() {
        let x = (i % SIZE[0] as usize) as f64 - f64::from(SIZE[0] / 2);
        let y = (i / SIZE[0] as usize) as f64 - f64::from(SIZE[1] / 2);
        // Leave out the pixels that are only partly in the disk.
        if x.hypot(y) < scale - 1.0 {
            sum += (*count as f64 - mean).powi(2) / mean;
            pixels += 1.0;
        }
    }
    // The chi-squared test. For even points, the sum is the number of pixels,
    // give or take a few times this error.
    let error = (2.0f64 * pixels).sqrt();
    assert!(pixels > 90_000.0 && mean > 300.0);
    assert!(
        (sum - pixels).abs() < 5.0 * error,
        "{sum} for {pixels} pixels, error {error}"
    );
}

/// Three live frames together have the same points as one long request. So
/// they follow each other in the random stream, and share nothing.
#[test]
fn live_frames_are_new_and_do_not_overlap() {
    let Some(mut renderer) = renderer() else {
        return;
    };
    // The ellipsoid makes its points in another way, and the polygon has an
    // extra buffer.
    let polygon = (ShapeName::Polygon, false);
    let kinds = [
        (ShapeName::Sphere, false),
        (ShapeName::Ellipsoid, true),
        polygon,
    ];
    let ways = kinds.map(|kind| [Draw::Direct, Draw::Compute].map(|draw| (kind, draw)));
    for ((shape, surface), draw) in ways.into_iter().flatten() {
        // Another scene first, so the frames start at the first block.
        let other = scene(ShapeName::Disk, Mode::Stored, Draw::Compute);
        counts(&mut renderer, &other, true);

        let live = Scene {
            surface,
            ..scene(shape, Mode::Live, draw)
        };
        let mut frames = Vec::new();
        for i in 0..3 {
            frames.push(counts(&mut renderer, &live, true));
            assert_eq!(renderer.first_block(), i * POINTS / BLOCK as u64);
        }
        // Even points differ on many pixels.
        assert!(moved(&frames[0], &frames[1]) > POINTS / 10);
        assert!(moved(&frames[1], &frames[2]) > POINTS / 10);

        let sum: Vec<u64> = (0..frames[0].len())
            .map(|i| frames.iter().map(|f| f[i]).sum())
            .collect();
        let long = Scene {
            points: 3 * POINTS,
            surface,
            ..scene(shape, Mode::Stored, draw)
        };
        assert_eq!(sum, counts(&mut renderer, &long, true));
    }
}

#[test]
fn a_pause_keeps_the_points() {
    let Some(mut renderer) = renderer() else {
        return;
    };
    let live = scene(ShapeName::Cuboid, Mode::Live, Draw::Direct);
    counts(&mut renderer, &live, true);
    let shown = counts(&mut renderer, &live, true);
    assert_eq!(shown, counts(&mut renderer, &live, false));
    let mut turned = live;
    turned.camera.turn([50.0, 0.0].into());
    assert_ne!(shown, counts(&mut renderer, &turned, false));
    assert_eq!(shown, counts(&mut renderer, &live, false));
    assert_ne!(shown, counts(&mut renderer, &live, true));
}

#[test]
fn build_up_becomes_the_stored_picture() {
    let Some(mut renderer) = renderer() else {
        return;
    };
    let build = scene(ShapeName::Sphere, Mode::BuildUp, Draw::Direct);
    let first = counts(&mut renderer, &build, true);
    for _ in 1..6 {
        counts(&mut renderer, &build, true);
    }
    let sum = counts(&mut renderer, &build, false);
    assert_eq!(renderer.total(), 6 * POINTS);
    let stored = Scene {
        points: 6 * POINTS,
        ..scene(ShapeName::Sphere, Mode::Stored, Draw::Compute)
    };
    assert_eq!(sum, counts(&mut renderer, &stored, true));

    // A move of the camera starts again, from the same points.
    counts(&mut renderer, &build, true);
    let mut turned = build;
    turned.camera.turn([50.0, 0.0].into());
    counts(&mut renderer, &turned, true);
    assert_eq!(renderer.total(), POINTS);
    assert_eq!(first, counts(&mut renderer, &build, true));
}

/// All the points are on one pixel here, and there are more than 2^32.
#[test]
fn a_pixel_can_count_billions() {
    let Some(mut renderer) = renderer() else {
        return;
    };
    let mut build = scene(ShapeName::Sphere, Mode::BuildUp, Draw::Direct);
    build.points = 1_500_000_000;
    build.camera.zoom = 1e-4;
    for _ in 0..3 {
        counts(&mut renderer, &build, true);
    }
    let counts = counts(&mut renderer, &build, false);
    let middle = counts.len() / 2;
    assert_eq!(counts[middle], 4_500_000_000);
    assert_eq!(counts.iter().sum::<u64>(), 4_500_000_000);
    assert_eq!(renderer.total(), 4_500_000_000);
}

#[test]
fn large_points_and_slices_are_right() {
    let Some(mut renderer) = renderer() else {
        return;
    };
    let mut large = scene(ShapeName::Sphere, Mode::Live, Draw::Direct);
    large.point_size = Some(3);
    let sum: u64 = counts(&mut renderer, &large, true).iter().sum();
    assert_eq!(sum, 9 * POINTS);

    let mut slice = scene(ShapeName::Sphere, Mode::Live, Draw::Direct);
    slice.slice = true;
    // The share of a ball between two planes at 0.06 from the middle.
    let share = 1.5 * 0.06 - 0.5 * 0.06f64.powi(3);
    let expected = share * POINTS as f64;
    for draw in [Draw::Direct, Draw::Compute, Draw::Raster] {
        slice.draw = draw;
        let sum: u64 = counts(&mut renderer, &slice, true).iter().sum();
        let error = (expected * (1.0 - share)).sqrt();
        assert!((sum as f64 - expected).abs() < 5.0 * error, "{sum}");
    }
}

#[test]
fn a_picture_shows_the_counts_and_the_text() {
    let Some(mut renderer) = renderer() else {
        return;
    };
    let disk = scene(ShapeName::Disk, Mode::Live, Draw::Direct);
    let text = Text {
        lines: vec!["HHHH".into()],
        zoom: 1,
    };
    let picture = renderer.picture(&disk, SIZE, &text, true).unwrap();
    let blue = |x: u32, y: u32| picture.pixels[((y * SIZE[0] + x) * 4 + 2) as usize];
    let empty = blue(SIZE[0] - 1, SIZE[1] - 1);
    // The mean of a patch, because single pixels have noise.
    let patch = (0..400).map(|i| u32::from(blue(310 + i % 20, 190 + i / 20)));
    assert!(patch.sum::<u32>() / 400 > u32::from(empty) + 80);
    let letters = (0..48).filter(|x| blue(*x, 5) > 200).count();
    assert!((8..40).contains(&letters), "{letters}");
}

#[test]
fn too_many_points_give_an_error() {
    let Some(mut renderer) = renderer() else {
        return;
    };
    let target = renderer.new_target(SIZE);
    let view = target.create_view(&Default::default());
    let mut huge = scene(ShapeName::Sphere, Mode::Stored, Draw::Compute);
    huge.points = 4_000_000_000;
    let limit = renderer.render(&huge, &view, SIZE, &Text::default(), true);
    match limit {
        Err(Error::TooLittleMemory { asked, fit }) => {
            assert_eq!(asked, huge.points);
            assert!(fit < asked);
        }
        // A computer with 48 GB for the GPU has no problem.
        other => assert_eq!(other, Ok(true)),
    }
    // It works again after the error.
    let good = scene(ShapeName::Sphere, Mode::Stored, Draw::Compute);
    let sum: u64 = counts(&mut renderer, &good, true).iter().sum();
    assert_eq!(sum, POINTS);
}
