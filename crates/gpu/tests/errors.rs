//! Bad requests must give an error, not a panic. Skipped without a GPU.

use ubiquitous_umbrella::{Disk, Sphere};
use ubiquitous_umbrella_gpu::{Error, Gpu};

fn gpu() -> Option<Gpu> {
    match Gpu::new() {
        Ok(gpu) => Some(gpu),
        Err(Error::NoGpu(why)) if std::env::var_os("UMBRELLA_REQUIRE_GPU").is_none() => {
            println!("SKIPPED, no GPU: {why}");
            None
        }
        Err(e) => panic!("{e}"),
    }
}

#[test]
fn bad_requests_are_refused() {
    let Some(gpu) = gpu() else { return };
    let sphere = Sphere::new(1.0, [0.0; 3]).unwrap();

    let max = gpu.max_points::<3>();
    for asked in [max + 1, usize::MAX] {
        assert_eq!(
            gpu.sample_interior(&sphere, asked, 1).err(),
            Some(Error::TooManyPoints { asked, max })
        );
    }

    let points = gpu.sample_interior(&sphere, 10, 1).unwrap();
    assert_eq!(
        gpu.read_into(&points, &mut [[0.0; 3]; 9]),
        Err(Error::WrongLength {
            points: 10,
            output: 9
        })
    );

    let huge = Disk::new(1e39, [0.0; 2]).unwrap();
    assert_eq!(
        gpu.sample_surface(&huge, 10, 1).err(),
        Some(Error::ShapeTooLarge)
    );
}

#[test]
fn points_of_another_gpu_are_refused() {
    let (Some(gpu), Some(other)) = (gpu(), gpu()) else {
        return;
    };
    let sphere = Sphere::new(1.0, [0.0; 3]).unwrap();
    let points = other.sample_interior(&sphere, 10, 1).unwrap();
    assert!(matches!(
        gpu.fill_interior(&sphere, &points, 1),
        Err(Error::Gpu(_))
    ));
    assert!(matches!(gpu.read(&points), Err(Error::Gpu(_))));
    // Both still work after the error.
    assert_eq!(gpu.sample_interior(&sphere, 10, 1).unwrap().len(), 10);
    assert_eq!(other.read(&points).unwrap().len(), 10);
}
