use std::sync::{mpsc, Mutex, PoisonError};

use wgpu::util::{BufferInitDescriptor, DeviceExt};

use crate::{
    params::Params,
    shapes::{GpuShape, Kernel, KERNELS},
    Error,
};

/// Invocations per workgroup. Every GPU that wgpu supports allows 256.
const WORKGROUP: u32 = 256;

/// A dispatch has at most 65535 workgroups per direction. Rows of workgroups
/// go past this limit: 65535 rows hold more points than any buffer.
const ROW: u32 = 256;

/// Points that one invocation makes, after one call of `start` in the shader.
pub const POINTS_PER_INVOCATION: u32 = 8;

/// Size of each buffer used to copy points to normal memory.
const STAGING_BYTES: u64 = 32 << 20;

/// A connection to the GPU, with one compiled shader per kind of point.
/// Creating it is slow, so create it once and keep it.
pub struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    /// Same order as [`KERNELS`].
    pipelines: Vec<wgpu::ComputePipeline>,
    /// Two buffers: the GPU fills one while the CPU empties the other.
    staging: Mutex<Option<[wgpu::Buffer; 2]>>,
}

/// Points in the memory of the GPU.
pub struct Points<const D: usize> {
    buffer: wgpu::Buffer,
    len: usize,
}

impl<const D: usize> Points<D> {
    /// The coordinates as f32, one point after the other, without holes.
    /// In WGSL, read it as `array<f32>`: an `array<vec3f>` has holes.
    ///
    /// The buffer is longer than the points when there are 0 points, because
    /// a shader cannot use an empty buffer.
    pub fn buffer(&self) -> &wgpu::Buffer {
        &self.buffer
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn bytes(&self) -> u64 {
        bytes::<D>(self.len)
    }
}

fn bytes<const D: usize>(points: usize) -> u64 {
    (points * size_of::<[f32; D]>()) as u64
}

impl Gpu {
    /// Uses the fastest GPU of this computer. A program that only imitates a
    /// GPU is refused, because the CPU crate is faster.
    pub fn new() -> Result<Self, Error> {
        let mut options = wgpu::InstanceDescriptor::new_without_display_handle();
        options.backends = wgpu::Backends::PRIMARY;
        // Refuse a buffer before the memory is full. Otherwise the driver can
        // move data of other programs out, which makes everything slow.
        options.memory_budget_thresholds.for_resource_creation = Some(95);
        let instance = wgpu::Instance::new(options);
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        }))
        .map_err(|e| Error::NoGpu(e.to_string()))?;
        let info = adapter.get_info();
        if info.device_type == wgpu::DeviceType::Cpu {
            return Err(Error::NoGpu(format!("{} is not a real GPU", info.name)));
        }
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            // The default limits stop at 128 MiB per buffer.
            required_limits: adapter.limits(),
            ..Default::default()
        }))
        .map_err(|e| Error::NoGpu(e.to_string()))?;
        Self::with_device(device, queue)
    }

    /// Uses the device of the caller. A buffer belongs to one device, so a
    /// program that already uses wgpu needs this to read the points.
    pub fn with_device(device: wgpu::Device, queue: wgpu::Queue) -> Result<Self, Error> {
        let pipelines = catch_errors(&device, || {
            KERNELS.iter().map(|k| compile(&device, k)).collect()
        })?;
        Ok(Self {
            device,
            queue,
            pipelines,
            staging: Mutex::new(None),
        })
    }

    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    /// The most points that one request can hold.
    pub fn max_points<const D: usize>(&self) -> usize {
        let limits = self.device.limits();
        let bytes = limits
            .max_buffer_size
            .min(limits.max_storage_buffer_binding_size)
            // The shader counts the coordinates with a u32.
            .min(u64::from(u32::MAX) * 4);
        usize::try_from(bytes).unwrap_or(usize::MAX) / size_of::<[f32; D]>()
    }

    /// Makes room for `n` points on the GPU. They are 0 until they are filled.
    pub fn allocate<const D: usize>(&self, n: usize) -> Result<Points<D>, Error> {
        let max = self.max_points::<D>();
        if n > max {
            return Err(Error::TooManyPoints { asked: n, max });
        }
        let buffer = catch_errors(&self.device, || {
            self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("points"),
                size: bytes::<D>(n.max(1)),
                usage: wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::COPY_SRC
                    | wgpu::BufferUsages::VERTEX,
                mapped_at_creation: false,
            })
        })?;
        Ok(Points { buffer, len: n })
    }

    /// Returns `n` uniform points inside the shape.
    ///
    /// Like all functions that make points, it returns when the GPU has the
    /// work, not when the points are ready. Later work on the same queue sees
    /// the points. Use [`Gpu::wait`] to wait for them.
    pub fn sample_interior<const D: usize>(
        &self,
        shape: &impl GpuShape<D>,
        n: usize,
        seed: u64,
    ) -> Result<Points<D>, Error> {
        let points = self.allocate(n)?;
        self.fill_interior(shape, &points, seed)?;
        Ok(points)
    }

    /// Returns `n` uniform points on the boundary of the shape.
    pub fn sample_surface<const D: usize>(
        &self,
        shape: &impl GpuShape<D>,
        n: usize,
        seed: u64,
    ) -> Result<Points<D>, Error> {
        let points = self.allocate(n)?;
        self.fill_surface(shape, &points, seed)?;
        Ok(points)
    }

    /// Replaces all the points with uniform points inside the shape.
    pub fn fill_interior<const D: usize>(
        &self,
        shape: &impl GpuShape<D>,
        points: &Points<D>,
        seed: u64,
    ) -> Result<(), Error> {
        self.fill_interior_from(shape, points, seed, 0)
    }

    /// Replaces all the points with uniform points on the boundary.
    pub fn fill_surface<const D: usize>(
        &self,
        shape: &impl GpuShape<D>,
        points: &Points<D>,
        seed: u64,
    ) -> Result<(), Error> {
        self.fill_surface_from(shape, points, seed, 0)
    }

    /// Like [`Gpu::fill_interior`], but skips the first blocks of the seed.
    /// The points are the ones that a long request has after `first_block`
    /// times [`BLOCK`](ubiquitous_umbrella::BLOCK) points. Requests that use
    /// other blocks never share a random number.
    pub fn fill_interior_from<const D: usize>(
        &self,
        shape: &impl GpuShape<D>,
        points: &Points<D>,
        seed: u64,
        first_block: u64,
    ) -> Result<(), Error> {
        self.fill(shape, false, points, seed, first_block)
    }

    /// Like [`Gpu::fill_interior_from`], for the boundary.
    pub fn fill_surface_from<const D: usize>(
        &self,
        shape: &impl GpuShape<D>,
        points: &Points<D>,
        seed: u64,
        first_block: u64,
    ) -> Result<(), Error> {
        self.fill(shape, true, points, seed, first_block)
    }

    fn fill<const D: usize, S: GpuShape<D>>(
        &self,
        shape: &S,
        surface: bool,
        points: &Points<D>,
        seed: u64,
        first_block: u64,
    ) -> Result<(), Error> {
        // `allocate` made sure that the number of points fits.
        let count = points.len as u32;
        let params = Params::new(&shape.values(surface), surface, count, seed, first_block)?;
        let parts = shape.parts(surface)?;
        if count == 0 {
            return Ok(());
        }
        let pipeline = &self.pipelines[S::FIRST_KERNEL + usize::from(surface)];
        let groups = count.div_ceil(WORKGROUP * POINTS_PER_INVOCATION);
        catch_errors(&self.device, || {
            let uniform = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("params"),
                size: size_of::<Params>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.queue
                .write_buffer(&uniform, 0, bytemuck::bytes_of(&params));
            let list = (!parts.is_empty()).then(|| {
                self.device.create_buffer_init(&BufferInitDescriptor {
                    label: Some("parts"),
                    contents: bytemuck::cast_slice(&parts),
                    usage: wgpu::BufferUsages::STORAGE,
                })
            });
            let buffers = [Some(&uniform), Some(&points.buffer), list.as_ref()];
            let entries: Vec<_> = (0..)
                .zip(buffers.into_iter().flatten())
                .map(|(binding, buffer)| wgpu::BindGroupEntry {
                    binding,
                    resource: buffer.as_entire_binding(),
                })
                .collect();
            let bindings = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &pipeline.get_bind_group_layout(0),
                entries: &entries,
            });
            let mut encoder = self.device.create_command_encoder(&Default::default());
            {
                let mut pass = encoder.begin_compute_pass(&Default::default());
                pass.set_pipeline(pipeline);
                pass.set_bind_group(0, &bindings, &[]);
                pass.dispatch_workgroups(groups.min(ROW), groups.div_ceil(ROW), 1);
            }
            self.queue.submit([encoder.finish()]);
        })
    }

    /// Waits until the GPU has done all the work it was given.
    pub fn wait(&self) -> Result<(), Error> {
        self.wait_for(None)
    }

    fn wait_for(&self, submission_index: Option<wgpu::SubmissionIndex>) -> Result<(), Error> {
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index,
                timeout: None,
            })
            .map(drop)
            .map_err(|e| Error::Gpu(e.to_string()))
    }

    /// Copies the points to normal memory.
    pub fn read<const D: usize>(&self, points: &Points<D>) -> Result<Vec<[f32; D]>, Error> {
        let mut out = vec![[0.0; D]; points.len];
        self.read_into(points, &mut out)?;
        Ok(out)
    }

    /// Copies the points to `out`, which must have the same length.
    pub fn read_into<const D: usize>(
        &self,
        points: &Points<D>,
        out: &mut [[f32; D]],
    ) -> Result<(), Error> {
        if out.len() != points.len {
            return Err(Error::WrongLength {
                points: points.len,
                output: out.len(),
            });
        }
        if points.is_empty() {
            return Ok(());
        }
        // The buffers hold nothing between two calls, so a panic in another
        // thread cannot have left them half done.
        let mut staging = self.staging.lock().unwrap_or_else(PoisonError::into_inner);
        // Taken out: after an error they may still be mapped, so drop them.
        let buffers = match staging.take() {
            Some(buffers) => buffers,
            None => self.create_staging()?,
        };
        self.copy_in_chunks(points, bytemuck::cast_slice_mut(out), &buffers)?;
        *staging = Some(buffers);
        Ok(())
    }

    fn create_staging(&self) -> Result<[wgpu::Buffer; 2], Error> {
        catch_errors(&self.device, || {
            [0, 1].map(|_| {
                self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("staging"),
                    size: STAGING_BYTES,
                    usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            })
        })
    }

    fn copy_in_chunks<const D: usize>(
        &self,
        points: &Points<D>,
        out: &mut [u8],
        buffers: &[wgpu::Buffer; 2],
    ) -> Result<(), Error> {
        debug_assert_eq!(out.len() as u64, points.bytes());
        let mut chunks = out.chunks_mut(STAGING_BYTES as usize).enumerate();
        let mut start = |(index, chunk): (usize, _)| {
            self.start_copy(
                points,
                index as u64 * STAGING_BYTES,
                &buffers[index % 2],
                chunk,
            )
        };
        let mut running = chunks.next().map(&mut start).transpose()?;
        while let Some(copy) = running {
            // Start the next copy first, so the GPU works while the CPU does.
            let next = chunks.next().map(&mut start).transpose()?;
            self.finish_copy(copy)?;
            running = next;
        }
        Ok(())
    }

    fn start_copy<'a, const D: usize>(
        &self,
        points: &Points<D>,
        offset: u64,
        staging: &'a wgpu::Buffer,
        out: &'a mut [u8],
    ) -> Result<Copy<'a>, Error> {
        let size = out.len() as u64;
        let (sender, mapped) = mpsc::channel();
        let submission = catch_errors(&self.device, || {
            let mut encoder = self.device.create_command_encoder(&Default::default());
            encoder.copy_buffer_to_buffer(&points.buffer, offset, staging, 0, size);
            let submission = self.queue.submit([encoder.finish()]);
            staging.map_async(wgpu::MapMode::Read, ..size, move |result| {
                // The receiver is gone only when the copy was given up.
                let _ = sender.send(result);
            });
            submission
        })?;
        Ok(Copy {
            staging,
            submission,
            mapped,
            out,
        })
    }

    fn finish_copy(&self, copy: Copy<'_>) -> Result<(), Error> {
        self.wait_for(copy.submission)?;
        match copy.mapped.recv() {
            Ok(Ok(())) => {}
            Ok(Err(e)) => return Err(Error::Gpu(e.to_string())),
            Err(e) => return Err(Error::Gpu(e.to_string())),
        }
        let size = copy.out.len() as u64;
        let view = copy
            .staging
            .get_mapped_range(..size)
            .map_err(|e| Error::Gpu(e.to_string()))?;
        copy.out.copy_from_slice(&view);
        drop(view);
        copy.staging.unmap();
        Ok(())
    }
}

/// A copy to a staging buffer that the GPU is working on.
struct Copy<'a> {
    staging: &'a wgpu::Buffer,
    submission: Option<wgpu::SubmissionIndex>,
    mapped: mpsc::Receiver<Result<(), wgpu::BufferAsyncError>>,
    out: &'a mut [u8],
}

fn compile(device: &wgpu::Device, kernel: &Kernel) -> wgpu::ComputePipeline {
    let points = kernel.source();
    let fill = include_str!("fill.wgsl");
    let source = format!(
        "const ROW = {ROW}u;
        const WORKGROUP = {WORKGROUP}u;
        {points}
        {fill}"
    );
    let shader = wgpu::ShaderModuleDescriptor {
        label: Some(kernel.name),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    };
    // By default, wgpu adds a counter to each loop, in case it never ends.
    // That stops the driver from unrolling the loops, and points in 3D take
    // twice as long. The other checks cost nothing here, so they stay.
    let checks = wgpu::ShaderRuntimeChecks {
        force_loop_bounding: false,
        ..wgpu::ShaderRuntimeChecks::checked()
    };
    // SAFETY: the shader must have no infinite loop. Its loops count up to a
    // constant or halve a number. One loop, for the ellipsoid, waits for a
    // good draw. At least 86 % of the draws are good, and `check_range` keeps
    // out the values that could change this.
    let module = unsafe { device.create_shader_module_trusted(shader, checks) };
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(kernel.name),
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    })
}

/// Runs `work` and returns its errors. Without this, wgpu panics on errors.
fn catch_errors<T>(device: &wgpu::Device, work: impl FnOnce() -> T) -> Result<T, Error> {
    let filters = [
        wgpu::ErrorFilter::Validation,
        wgpu::ErrorFilter::Internal,
        wgpu::ErrorFilter::OutOfMemory,
    ];
    let scopes = filters.map(|filter| device.push_error_scope(filter));
    let result = work();
    let mut first_error = None;
    // Scopes must be closed in reverse order.
    for scope in scopes.into_iter().rev() {
        let error = pollster::block_on(scope.pop());
        first_error = first_error.or(error);
    }
    match first_error {
        None => Ok(result),
        Some(wgpu::Error::OutOfMemory { .. }) => Err(Error::OutOfMemory),
        Some(error) => Err(Error::Gpu(error.to_string())),
    }
}
