//! Measures how many points the viewer can show.
//!
//! `cargo run --release -p ubiquitous-umbrella-viewer --example speed`
//!
//! There is no window. Each frame turns the camera a little, so each frame
//! counts all the points again. The next frame starts when the GPU is done.

use std::time::{Duration, Instant};

use umbrella_viewer::{
    camera::Camera,
    render::{short, Draw, Error, Mode, Renderer, Scene, Text},
    shape::ShapeName,
};

const SIZE: [u32; 2] = [1600, 1000];
const MILLION: u64 = 1_000_000;

fn main() -> Result<(), Error> {
    let mut renderer = Renderer::offscreen()?;
    let info = renderer.gpu().device().adapter_info();
    println!("{}, {} {}", info.name, info.driver, info.driver_info);
    println!("Milliseconds per frame: median (slowest 10 %)");
    let only: Vec<String> = std::env::args().skip(1).collect();
    let wants = |part: &str| only.is_empty() || only.iter().any(|o| o == part);

    let ways = [
        ("stored", Mode::Stored, Draw::Compute),
        ("stored", Mode::Stored, Draw::Raster),
        ("live", Mode::Live, Draw::Direct),
        ("live", Mode::Live, Draw::Compute),
        ("live", Mode::Live, Draw::Raster),
        ("build-up", Mode::BuildUp, Draw::Direct),
    ];
    for surface in [true, false] {
        for (name, mode, draw) in ways {
            if !wants(name) {
                continue;
            }
            let part = if surface { "surface" } else { "interior" };
            println!("\nSphere {part}, {name}, {draw:?}");
            println!(
                "{:>14}  {:<16} {:<16} {:<8} {:<8} {:<8}",
                "points", "whole frame", "60 per second", "making", "counting", "showing"
            );
            for millions in [1, 10, 50, 100, 200, 400, 500, 600, 800, 1000] {
                let scene = sphere(surface, mode, draw, millions);
                // Without a break, then like a screen with 60 pictures.
                let busy = match measure(&mut renderer, scene, None) {
                    Ok(measured) => measured,
                    Err(error @ Error::TooLittleMemory { .. }) => {
                        println!("{:>14}  {error}", short(scene.points));
                        break;
                    }
                    Err(error) => return Err(error),
                };
                let paced = measure(&mut renderer, scene, Some(Duration::from_micros(16_667)))?;
                println!(
                    "{:>14}  {:<16} {:<16} {:<8.2} {:<8.2} {:<8.2}",
                    short(scene.points),
                    format!("{:.2} ({:.2})", busy.frame, busy.slow),
                    format!("{:.2} ({:.2})", paced.frame, paced.slow),
                    busy.making,
                    busy.counting,
                    busy.showing
                );
                if busy.frame > 100.0 {
                    break;
                }
            }
            for limit in [60.0, 30.0] {
                let most = most_points(&mut renderer, surface, mode, draw, 1e3 / limit)?;
                println!("Most points at {limit} frames per second: {}", short(most));
            }
        }
    }
    if wants("zoom") {
        measure_zoom(&mut renderer)?;
    }
    if wants("shapes") {
        measure_shapes(&mut renderer)?;
    }
    Ok(())
}

/// The same points take longer when they are spread over more pixels. The likely
/// reason is that fewer of the counters are in the fast memory of the GPU.
fn measure_zoom(renderer: &mut Renderer) -> Result<(), Error> {
    println!("\nSphere surface, 100 million points, by zoom");
    println!(
        "{:>6} {:>12} {:<16} {:<16}",
        "zoom", "pixels", "stored", "live"
    );
    for zoom in [0.25, 0.5, 0.62, 1.0, 2.0, 4.0] {
        let mut cells = Vec::new();
        for (mode, draw) in [(Mode::Stored, Draw::Compute), (Mode::Live, Draw::Direct)] {
            let mut scene = sphere(true, mode, draw, 100);
            scene.camera.zoom = zoom;
            let time = measure(renderer, scene, None)?;
            cells.push(format!("{:.2} ({:.2})", time.frame, time.slow));
        }
        let pixels = renderer.read_totals()?.iter().filter(|t| **t > 0).count();
        println!("{zoom:>6} {pixels:>12} {:<16} {:<16}", cells[0], cells[1]);
    }
    Ok(())
}

/// Each shape in its usual view, with new points in each frame.
fn measure_shapes(renderer: &mut Renderer) -> Result<(), Error> {
    println!("\n100 million new points per frame, by shape");
    println!("{:>16} {:<16} {:<16}", "", "interior", "surface");
    for &shape in ShapeName::all() {
        let mut cells = Vec::new();
        for surface in [false, true] {
            let scene = Scene {
                shape,
                camera: Camera::usual(shape, false),
                ..sphere(surface, Mode::Live, Draw::Direct, 100)
            };
            let time = measure(renderer, scene, None)?;
            cells.push(format!("{:.2} ({:.2})", time.frame, time.slow));
        }
        println!("{:>16} {:<16} {:<16}", shape.text(), cells[0], cells[1]);
    }
    Ok(())
}

fn sphere(surface: bool, mode: Mode, draw: Draw, millions: u64) -> Scene {
    Scene {
        shape: ShapeName::Sphere,
        surface,
        mode,
        draw,
        points: millions * MILLION,
        seed: 1,
        slice: false,
        camera: Camera::usual(ShapeName::Sphere, false),
        point_size: Some(1),
        log: false,
    }
}

/// The most points, in steps of 5 million, for which 9 of 10 frames are done
/// in `limit` milliseconds.
fn most_points(
    renderer: &mut Renderer,
    surface: bool,
    mode: Mode,
    draw: Draw,
    limit: f64,
) -> Result<u64, Error> {
    let (mut good, mut bad) = (0, 200);
    while bad - good > 1 {
        let middle = (good + bad) / 2;
        let scene = sphere(surface, mode, draw, middle * 5);
        let fits = match measure(renderer, scene, None) {
            Ok(measured) => measured.slow <= limit,
            Err(Error::TooLittleMemory { .. }) => false,
            Err(error) => return Err(error),
        };
        if fits {
            good = middle;
        } else {
            bad = middle;
        }
    }
    Ok(good * 5 * MILLION)
}

#[derive(Default)]
struct Measured {
    frame: f64,
    slow: f64,
    making: f64,
    counting: f64,
    showing: f64,
}

/// Draws for 2 seconds and measures the second half. With `pace`, a frame
/// waits for its turn, so the GPU has breaks and lowers its clocks.
fn measure(
    renderer: &mut Renderer,
    mut scene: Scene,
    pace: Option<Duration>,
) -> Result<Measured, Error> {
    let target = renderer.new_target(SIZE);
    let target = target.create_view(&Default::default());
    let mut frames = Vec::new();
    let mut parts = Vec::new();
    // The first frame may have to make the points.
    renderer.render(&scene, &target, SIZE, &Text::default(), true)?;
    renderer.gpu().wait()?;
    let start = Instant::now();
    while start.elapsed().as_secs_f64() < 2.0 {
        // In build-up, a new camera would start the picture again.
        if scene.mode != Mode::BuildUp {
            scene.camera.around += 0.5;
        }
        let one = Instant::now();
        renderer.render(&scene, &target, SIZE, &Text::default(), true)?;
        renderer.gpu().wait()?;
        frames.push(one.elapsed().as_secs_f64() * 1e3);
        parts.push(renderer.times().unwrap_or_default());
        if let Some(pace) = pace {
            std::thread::sleep(pace.saturating_sub(one.elapsed()));
        }
    }
    frames.drain(..frames.len() / 2);
    parts.drain(..parts.len() / 2);
    let at = |mut list: Vec<f64>, share: usize| {
        list.sort_by(f64::total_cmp);
        list[(list.len() - 1) * share / 10]
    };
    Ok(Measured {
        frame: at(frames.clone(), 5),
        slow: at(frames, 9),
        making: at(parts.iter().map(|p| p.making).collect(), 5),
        counting: at(parts.iter().map(|p| p.counting).collect(), 5),
        showing: at(parts.iter().map(|p| p.showing).collect(), 5),
    })
}
