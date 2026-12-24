//! Makes points inside a shader of the caller, without storing them.
//!
//! Put [`source`] at the top of a compute shader, and bind a uniform buffer
//! with [`params`] at group 0, binding 0. In the shader, `start(first)`
//! prepares 8 points, and `point(0)` to `point(7)` return them. `first` must
//! be a multiple of 8. The points are the same as in a buffer.
//!
//! The code also has a few constants and helper functions. The compiler
//! refuses a shader that uses one of these names again.

pub use crate::gpu::POINTS_PER_INVOCATION;
use crate::{
    params::Params,
    shapes::{GpuShape, KERNELS},
    Error,
};

/// The WGSL code for this kind of shape. It does not depend on the sizes.
pub fn source<const D: usize, S: GpuShape<D>>(_shape: &S, surface: bool) -> String {
    KERNELS[S::FIRST_KERNEL + usize::from(surface)].source()
}

/// The bytes of the uniform buffer. The shader finds `count` in
/// `params.count`. It is only for the shader of the caller.
pub fn params<const D: usize>(
    shape: &impl GpuShape<D>,
    surface: bool,
    count: u32,
    seed: u64,
    first_block: u64,
) -> Result<Vec<u8>, Error> {
    let params = Params::new(&shape.values(surface), surface, count, seed, first_block)?;
    Ok(bytemuck::bytes_of(&params).to_vec())
}
