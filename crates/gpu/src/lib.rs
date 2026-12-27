//! Uniform random points in and on geometric shapes, made on the GPU.
//!
//! The same seed gives the same points as the `ubiquitous-umbrella` crate,
//! rounded to f32.
//!
//! ```no_run
//! use ubiquitous_umbrella::Sphere;
//! use ubiquitous_umbrella_gpu::Gpu;
//!
//! let gpu = Gpu::new()?;
//! let sphere = Sphere::new(2.0, [0.0, 0.0, 0.0])?;
//! // These points stay on the GPU. `points.buffer()` gives them to a shader.
//! let points = gpu.sample_interior(&sphere, 1_000_000, 42)?;
//! // This copies them to normal memory.
//! let copy: Vec<[f32; 3]> = gpu.read(&points)?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

pub mod embed;
mod error;
mod gpu;
mod params;
mod shapes;

pub use error::Error;
pub use gpu::{Gpu, Points};
pub use shapes::GpuShape;
/// The version of wgpu that this crate uses. Its types are in the API.
pub use wgpu;
