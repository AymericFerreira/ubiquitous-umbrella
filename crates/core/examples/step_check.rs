//! Measures the solids of STEP files with random points: volume, area and
//! center. Compare them with the values of a CAD program.
use ubiquitous_umbrella::{Region, Shape, StepFile, Uniform};

/// Gives 1 for a try that works, and 0 for the others.
struct Tries<'a>(&'a dyn Region<3>);
impl Shape<3> for Tries<'_> {
    fn interior_point(&self, random: &mut Uniform) -> [f64; 3] {
        [f64::from(u8::from(self.0.interior_candidate(random).is_some())); 3]
    }
    fn surface_point(&self, random: &mut Uniform) -> [f64; 3] {
        [f64::from(u8::from(self.0.surface_candidate(random).is_some())); 3]
    }
}

fn main() {
    const N: usize = 4_000_000;
    let seed: u64 = std::env::var("SEED").map_or(1, |seed| seed.parse().unwrap());
    for path in std::env::args().skip(1) {
        let name = path.rsplit('/').next().unwrap().to_owned();
        let start = std::time::Instant::now();
        let file = match StepFile::read(&std::fs::read(&path).unwrap()) {
            Ok(file) => file,
            Err(error) => {
                println!("{name}: ERROR {error}");
                continue;
            }
        };
        let load = start.elapsed();
        for solid in file.solids() {
            let measure = |tries: Vec<[f64; 3]>, cover: f64| {
                let share = tries.iter().map(|t| t[0]).sum::<f64>() / N as f64;
                (
                    cover * share,
                    cover * (share * (1.0 - share) / N as f64).sqrt(),
                    share,
                )
            };
            let tries = Tries(solid);
            let (volume, volume_error, share) =
                measure(tries.sample_interior(N, 10 * seed), solid.interior_cover());
            let (area, area_error, surface_share) = measure(
                tries.sample_surface(N, 10 * seed + 1),
                solid.surface_cover(),
            );
            let start = std::time::Instant::now();
            let points = solid.sample_interior(N, 10 * seed + 2);
            let inside_time = start.elapsed();
            let start = std::time::Instant::now();
            solid.sample_surface(N, 10 * seed + 2);
            let surface_time = start.elapsed();
            let center = [0, 1, 2].map(|i| points.iter().map(|p| p[i]).sum::<f64>() / N as f64);
            let spread = [0, 1, 2].map(|i| {
                let sum: f64 = points.iter().map(|p| (p[i] - center[i]).powi(2)).sum();
                (sum / N as f64 / N as f64).sqrt()
            });
            println!(
                "{name}|{:?}|{}|{load:.0?}|{volume}|{volume_error}|{area}|{area_error}|{center:?}|{spread:?}|{share:.3}|{surface_share:.3}|{:.1}|{:.1}",
                file.unit().unwrap_or("?"), solid.face_count(),
                N as f64 / inside_time.as_secs_f64() / 1e6,
                N as f64 / surface_time.as_secs_f64() / 1e6,
            );
        }
    }
}
