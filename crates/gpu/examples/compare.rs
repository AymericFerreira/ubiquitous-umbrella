//! Compares the time of the GPU and of the CPU crate.
//!
//! `cargo run --release -p ubiquitous-umbrella-gpu --example compare`
//!
//! The versions take turns, so other programs slow them all down equally.

use std::{hint::black_box, time::Instant};

use rayon::prelude::*;
use ubiquitous_umbrella::{Disk, Sphere};
use ubiquitous_umbrella_gpu::{Error, Gpu, GpuShape};

/// Points, and how many times each version runs.
const SIZES: [(usize, usize); 10] = [
    (1_000, 201),
    (3_000, 201),
    (10_000, 201),
    (30_000, 201),
    (100_000, 201),
    (300_000, 101),
    (1_000_000, 101),
    (3_000_000, 51),
    (10_000_000, 31),
    (100_000_000, 11),
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let start = Instant::now();
    let gpu = Gpu::new()?;
    let created = start.elapsed();
    let info = gpu.device().adapter_info();
    println!(
        "{} ({:?}, {:?}, driver {}), created in {created:.0?}",
        info.name, info.device_type, info.backend, info.driver_info
    );
    println!("CPU threads: {}", rayon::current_num_threads());
    println!("Milliseconds: median (fastest 10 % - slowest 10 %)");

    compare(&gpu, "disk interior", &Disk::new(1.0, [0.0; 2])?, false)?;
    let sphere = Sphere::new(1.0, [0.0; 3])?;
    compare(&gpu, "sphere surface", &sphere, true)?;
    compare(&gpu, "sphere interior", &sphere, false)?;

    // Between two requests, a GPU lowers its clocks to save power, and it
    // needs some work to raise them again. So also measure a GPU that has no
    // breaks. This comes last, because it would help the versions above.
    println!(
        "\nGPU that is kept busy\n{:>11}  disk interior, sphere surface, sphere interior",
        "points"
    );
    for (n, _) in SIZES {
        let flat = gpu.allocate(n)?;
        let disk = Disk::new(1.0, [0.0; 2])?;
        let a = keep_busy(&gpu, |seed| gpu.fill_interior(&disk, &flat, seed))?;
        let points = gpu.allocate(n)?;
        let b = keep_busy(&gpu, |seed| gpu.fill_surface(&sphere, &points, seed))?;
        let c = keep_busy(&gpu, |seed| gpu.fill_interior(&sphere, &points, seed))?;
        println!("{n:>11}  {a}{b}{c}");
    }
    Ok(())
}

/// Runs the same work for 2 seconds and measures the second half.
fn keep_busy(gpu: &Gpu, fill: impl Fn(u64) -> Result<(), Error>) -> Result<String, Error> {
    let mut times = Vec::new();
    let start = Instant::now();
    while start.elapsed().as_secs() < 2 {
        let one = Instant::now();
        fill(times.len() as u64)?;
        gpu.wait()?;
        times.push(one.elapsed().as_secs_f64() * 1e3);
    }
    times.drain(..times.len() / 2);
    Ok(summary(times))
}

const VERSIONS: [&str; 6] = [
    "GPU",
    "GPU, new buffer",
    "GPU + copy",
    "GPU + copy, new Vec",
    "CPU f64",
    "CPU f64 to f32",
];

fn compare<const D: usize>(
    gpu: &Gpu,
    name: &str,
    shape: &impl GpuShape<D>,
    surface: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("\n{name}\n{:>11} {:>5}  {}", "points", "load", {
        VERSIONS.map(|v| format!("{v:<30}")).concat()
    });
    for (n, runs) in SIZES {
        // Memory is ready before the clock starts, on both sides.
        let points = gpu.allocate::<D>(n)?;
        let mut narrow = vec![[1f32; D]; n];
        let mut wide = vec![[1f64; D]; n];
        let fill_gpu = |seed| {
            if surface {
                gpu.fill_surface(shape, &points, seed)
            } else {
                gpu.fill_interior(shape, &points, seed)
            }
        };
        let sample_gpu = |seed| {
            if surface {
                gpu.sample_surface(shape, n, seed)
            } else {
                gpu.sample_interior(shape, n, seed)
            }
        };
        let fill_cpu = |out: &mut [[f64; D]], seed| {
            if surface {
                shape.fill_surface(out, seed)
            } else {
                shape.fill_interior(out, seed)
            }
        };
        let mut times = VERSIONS.map(|_| Vec::with_capacity(runs));
        // The first two rounds only warm up.
        for seed in 0..runs as u64 + 2 {
            for (version, times) in times.iter_mut().enumerate() {
                gpu.wait()?;
                let start = Instant::now();
                // Kept until the clock stops, so freeing is not measured.
                let mut new_points = None;
                let mut new_vec = None;
                match version {
                    0 => {
                        fill_gpu(seed)?;
                        gpu.wait()?;
                    }
                    1 => {
                        new_points = Some(sample_gpu(seed)?);
                        gpu.wait()?;
                    }
                    2 => {
                        fill_gpu(seed)?;
                        gpu.read_into(&points, &mut narrow)?;
                    }
                    3 => {
                        fill_gpu(seed)?;
                        new_vec = Some(gpu.read(&points)?);
                    }
                    4 => fill_cpu(&mut wide, seed),
                    _ => {
                        fill_cpu(&mut wide, seed);
                        // One thread is faster when there is little to do.
                        let least = ubiquitous_umbrella::BLOCK;
                        narrow
                            .par_iter_mut()
                            .with_min_len(least)
                            .zip(&wide)
                            .for_each(|(to, from)| *to = from.map(|v| v as f32));
                    }
                }
                let time = start.elapsed().as_secs_f64() * 1e3;
                black_box((&narrow, &wide, &new_points, &new_vec));
                if seed >= 2 {
                    times.push(time);
                }
            }
        }
        let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
        let load = load.split(' ').next().unwrap_or("?");
        let cells: String = times.into_iter().map(summary).collect();
        println!("{n:>11} {load:>5}  {cells}");
    }
    Ok(())
}

fn summary(mut times: Vec<f64>) -> String {
    times.sort_by(f64::total_cmp);
    let at = |share: usize| times[(times.len() - 1) * share / 10];
    let text = format!("{:.3} ({:.3} - {:.3})", at(5), at(1), at(9));
    format!("{text:<30}")
}
