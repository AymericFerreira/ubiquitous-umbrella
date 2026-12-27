//! Makes the points, counts them per pixel, and turns the counts into colors.

use std::{
    collections::HashMap,
    fmt, mem,
    sync::{Arc, Mutex, PoisonError},
};

use bytemuck::{Pod, Zeroable};
use clap::ValueEnum;
use ubiquitous_umbrella::BLOCK;
use ubiquitous_umbrella_gpu::{
    embed::{self, POINTS_PER_INVOCATION},
    wgpu::{self, util::DeviceExt},
    Gpu, GpuShape, Points,
};

use crate::{
    camera::Camera,
    shape::{with_shape, ShapeName},
    timer::{Timer, Times},
};

/// Invocations per workgroup, and workgroups in one row of a dispatch.
const WORKGROUP: u32 = 256;
const ROW: u32 = 256;

/// Most points in one buffer, and in one piece of work. It is a whole number
/// of blocks. Smaller pieces let other programs draw in between.
pub const PIECE: u64 = 1 << 25;

/// Most points in one frame. A pixel counts each point once at most, so the
/// 32-bit counter of a frame cannot overflow.
pub const MOST_POINTS: u64 = 4_000_000_000;

/// What each frame does with the points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Mode {
    /// Make the points once, and draw the same ones in each frame.
    Stored,
    /// Make new points for each frame, and forget the old ones.
    Live,
    /// Add new points in each frame, until the camera moves.
    BuildUp,
}

/// How the points get on the picture. All give the same counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Draw {
    /// The fastest one for the mode: stored for stored, direct for the others.
    Auto,
    /// Make and count the points in one shader. They never go to memory.
    Direct,
    /// Put the points in memory, then count them with a compute shader.
    Compute,
    /// Put the points in memory, then draw them like most programs do.
    Raster,
}

/// Everything that decides how a picture looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scene {
    pub shape: ShapeName,
    pub surface: bool,
    pub mode: Mode,
    pub draw: Draw,
    /// Points in memory, or new points per frame.
    pub points: u64,
    pub seed: u64,
    /// Show only a thin part around the middle.
    pub slice: bool,
    pub camera: Camera,
    /// Width of a point in pixels. `None` picks it from the number of points.
    pub point_size: Option<u32>,
    /// Bright for the logarithm of the count, not for the count.
    pub log: bool,
}

impl Scene {
    pub fn draw(&self) -> Draw {
        match (self.draw, self.mode) {
            (Draw::Auto, Mode::Stored) => Draw::Compute,
            (Draw::Auto, _) => Draw::Direct,
            (draw, _) => draw,
        }
    }

    /// Points are larger when there are few. Then each one is easy to see.
    pub fn point_size(&self, size: [u32; 2]) -> u32 {
        if self.draw() == Draw::Raster {
            // wgpu draws only points of one pixel.
            return 1;
        }
        let side = f64::from(size[0].min(size[1]));
        self.point_size.unwrap_or_else(|| {
            let usual = 0.45 * side / (self.points.max(1) as f64).sqrt();
            (usual.round() as u32).clamp(1, 4)
        })
    }

    pub fn can_slice(&self) -> bool {
        !self.shape.is_flat()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    Gpu(ubiquitous_umbrella_gpu::Error),
    /// The points do not fit in the memory of the GPU. `fit` is about how
    /// many do.
    TooLittleMemory {
        asked: u64,
        fit: u64,
    },
}

impl From<ubiquitous_umbrella_gpu::Error> for Error {
    fn from(error: ubiquitous_umbrella_gpu::Error) -> Self {
        Self::Gpu(error)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Gpu(error) => error.fmt(f),
            Self::TooLittleMemory { asked, fit } => write!(
                f,
                "{} points do not fit in the free memory of the GPU, about {} do",
                short(*asked),
                short(*fit)
            ),
        }
    }
}

impl std::error::Error for Error {}

/// A number that is easy to read, like 1.5 billion.
pub fn short(number: u64) -> String {
    let (unit, name) = match number {
        0..1_000_000 => return number.to_string(),
        1_000_000..1_000_000_000 => (1e6, "million"),
        1_000_000_000..1_000_000_000_000 => (1e9, "billion"),
        _ => (1e12, "trillion"),
    };
    let text = format!("{:.2}", number as f64 / unit);
    format!(
        "{} {name}",
        text.trim_end_matches('0').trim_end_matches('.')
    )
}

/// Points in the memory of the GPU. One of the lists is empty.
#[derive(Default)]
pub struct Cloud {
    pub flat: Vec<Points<2>>,
    pub solid: Vec<Points<3>>,
}

impl Cloud {
    /// The buffers, and how many points each one has.
    fn buffers(&self) -> Vec<(&wgpu::Buffer, u32)> {
        let flat = self.flat.iter().map(|p| (p.buffer(), p.len() as u32));
        let solid = self.solid.iter().map(|p| (p.buffer(), p.len() as u32));
        flat.chain(solid).collect()
    }
}

/// Cuts a number of points in pieces.
fn pieces(points: u64) -> impl Iterator<Item = u32> {
    (0..points.div_ceil(PIECE)).map(move |i| (points - i * PIECE).min(PIECE) as u32)
}

fn allocate<const D: usize>(gpu: &Gpu, points: u64) -> Result<Vec<Points<D>>, Error> {
    let mut list = Vec::new();
    for piece in pieces(points) {
        match gpu.allocate(piece as usize) {
            Ok(buffer) => list.push(buffer),
            Err(ubiquitous_umbrella_gpu::Error::OutOfMemory) => {
                return Err(Error::TooLittleMemory {
                    asked: points,
                    fit: list.len() as u64 * PIECE,
                })
            }
            Err(error) => return Err(error.into()),
        }
    }
    Ok(list)
}

fn fill<const D: usize>(
    gpu: &Gpu,
    shape: &impl GpuShape<D>,
    list: &[Points<D>],
    scene: &Scene,
    first_block: u64,
) -> Result<(), Error> {
    let mut block = first_block;
    for points in list {
        if scene.surface {
            gpu.fill_surface_from(shape, points, scene.seed, block)?;
        } else {
            gpu.fill_interior_from(shape, points, scene.seed, block)?;
        }
        block += points.len().div_ceil(BLOCK) as u64;
    }
    Ok(())
}

/// Same layout as `View` in the shaders.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct View {
    rows: [[f32; 4]; 3],
    slice: [f32; 4],
    size: [u32; 2],
    point: u32,
    padding: u32,
}

/// Same layout as `Look` in the shader.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Look {
    size: [u32; 2],
    converts: u32,
    is_log: u32,
    text: [u32; 2],
    zoom: u32,
    padding: u32,
}

/// Buffers that depend on the size of the picture.
struct Canvas {
    size: [u32; 2],
    counts: wgpu::Buffer,
    totals: wgpu::Buffer,
    parts: wgpu::Buffer,
    drawn: wgpu::TextureView,
}

/// Text to write over the picture.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Text {
    pub lines: Vec<String>,
    /// Size of a pixel of the letters.
    pub zoom: u32,
}

/// What the points in memory were made from.
type Made = (ShapeName, bool, u64, u64, u64);

pub struct Renderer {
    gpu: Gpu,
    /// The last error that wgpu reported outside of the points crate.
    problem: Arc<Mutex<Option<String>>>,
    stored: [wgpu::ComputePipeline; 2],
    direct: HashMap<(ShapeName, bool), wgpu::ComputePipeline>,
    raster: [wgpu::RenderPipeline; 2],
    raster_format: wgpu::TextureFormat,
    gather: wgpu::ComputePipeline,
    add: wgpu::ComputePipeline,
    measure: wgpu::ComputePipeline,
    show: wgpu::RenderPipeline,
    format: wgpu::TextureFormat,
    summary: wgpu::Buffer,
    font: wgpu::Buffer,
    canvas: Option<Canvas>,
    cloud: Cloud,
    made: Option<Made>,
    /// The scene and the size of the last counted frame.
    last: Option<(Scene, [u32; 2])>,
    /// The first block of random numbers that no frame has used.
    next_block: u64,
    /// The first block of the frame on the screen.
    shown_block: u64,
    total: u64,
    timer: Timer,
}

/// The features that make the viewer better, when the GPU has them.
pub fn wanted_features(adapter: &wgpu::Adapter) -> wgpu::Features {
    adapter.features() & (wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::FLOAT32_BLENDABLE)
}

/// Finds the GPU. `surface` is the window, if there is one.
pub fn find_gpu(
    instance: &wgpu::Instance,
    surface: Option<&wgpu::Surface<'_>>,
) -> Result<(wgpu::Adapter, wgpu::Device, wgpu::Queue), Error> {
    let no_gpu = |why: String| Error::Gpu(ubiquitous_umbrella_gpu::Error::NoGpu(why));
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: surface,
        ..Default::default()
    }))
    .map_err(|e| no_gpu(e.to_string()))?;
    let info = adapter.get_info();
    if info.device_type == wgpu::DeviceType::Cpu {
        return Err(no_gpu(format!("{} is not a real GPU", info.name)));
    }
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_features: wanted_features(&adapter),
        // The default limits are too small for many points.
        required_limits: adapter.limits(),
        ..Default::default()
    }))
    .map_err(|e| no_gpu(e.to_string()))?;
    Ok((adapter, device, queue))
}

pub fn new_instance() -> wgpu::Instance {
    let mut options = wgpu::InstanceDescriptor::new_without_display_handle();
    options.backends = wgpu::Backends::PRIMARY;
    // Refuse a buffer before the memory is full. The desktop needs some too.
    options.memory_budget_thresholds.for_resource_creation = Some(95);
    wgpu::Instance::new(options)
}

impl Renderer {
    /// A renderer without a window. Its pictures go to a texture.
    pub fn offscreen() -> Result<Self, Error> {
        let (_, device, queue) = find_gpu(&new_instance(), None)?;
        Self::new(device, queue, wgpu::TextureFormat::Rgba8Unorm)
    }

    /// `format` is the format of the pictures.
    pub fn new(
        device: wgpu::Device,
        queue: wgpu::Queue,
        format: wgpu::TextureFormat,
    ) -> Result<Self, Error> {
        let problem = Arc::new(Mutex::new(None));
        let seen = problem.clone();
        device.on_uncaptured_error(Arc::new(move |error: wgpu::Error| {
            // Keep the first one. The next ones often follow from it.
            seen.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .get_or_insert(error.to_string());
        }));
        let gpu = Gpu::with_device(device, queue)?;
        let device = gpu.device();

        let count = include_str!("shaders/count.wgsl");
        let stored = [2, 3].map(|dim| {
            let main = include_str!("shaders/stored.wgsl");
            let code = format!("const DIM = {dim}u;\n{count}\n{main}");
            compute(device, "stored", &code)
        });
        let can_blend = device
            .features()
            .contains(wgpu::Features::FLOAT32_BLENDABLE);
        // Without this feature, a pixel counts only up to 2048 per frame.
        let raster_format = if can_blend {
            wgpu::TextureFormat::R32Float
        } else {
            wgpu::TextureFormat::R16Float
        };
        let raster = [2, 3].map(|dim| raster_pipeline(device, dim, raster_format));
        let summary = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("summary"),
            size: 16,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let font: Vec<[u8; 8]> = font8x8::legacy::BASIC_LEGACY.to_vec();
        let font = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("font"),
            contents: font.as_flattened(),
            usage: wgpu::BufferUsages::STORAGE,
        });
        let renderer = Self {
            problem,
            stored,
            direct: HashMap::new(),
            raster,
            raster_format,
            gather: compute(device, "gather", include_str!("shaders/gather.wgsl")),
            add: compute(device, "finish", include_str!("shaders/finish.wgsl")),
            measure: compute(device, "measure", include_str!("shaders/measure.wgsl")),
            show: show_pipeline(device, format),
            format,
            summary,
            font,
            canvas: None,
            cloud: Cloud::default(),
            made: None,
            last: None,
            next_block: 0,
            shown_block: 0,
            total: 0,
            timer: Timer::new(&gpu),
            gpu,
        };
        renderer.check()?;
        Ok(renderer)
    }

    pub fn gpu(&self) -> &Gpu {
        &self.gpu
    }

    /// Points on the picture now, also the ones outside of the view.
    pub fn total(&self) -> u64 {
        self.total
    }

    /// The first block of random numbers of the last frame. A frame with n
    /// points uses n / BLOCK blocks, rounded up.
    pub fn first_block(&self) -> u64 {
        self.shown_block
    }

    /// Time of the last measured frame. `None` when the GPU cannot measure.
    pub fn times(&mut self) -> Option<Times> {
        self.timer.read(self.gpu.device())
    }

    fn check(&self) -> Result<(), Error> {
        let mut problem = self.problem.lock().unwrap_or_else(PoisonError::into_inner);
        match problem.take() {
            None => Ok(()),
            Some(text) => Err(ubiquitous_umbrella_gpu::Error::Gpu(text).into()),
        }
    }

    /// Draws one frame.
    ///
    /// `advance` asks for new points in the modes that make them. Without it,
    /// a frame shows the same points as the one before, also from a new place.
    /// Returns true when it had to count points.
    pub fn render(
        &mut self,
        scene: &Scene,
        target: &wgpu::TextureView,
        size: [u32; 2],
        text: &Text,
        advance: bool,
    ) -> Result<bool, Error> {
        if self.canvas.as_ref().is_none_or(|c| c.size != size) {
            self.canvas = None;
            self.last = None;
            self.canvas = Some(self.new_canvas(size));
            self.check()?;
        }
        // The colors do not change the counts.
        let mut counted = Scene {
            log: false,
            ..*scene
        };
        counted.slice &= scene.can_slice();
        let is_same = self.last == Some((counted, size));
        let adds = advance && scene.mode != Mode::Stored;
        let counts = adds || !is_same;
        if counts {
            // An error must not leave a scene that looks finished.
            let last = self.last.take();
            self.count(&counted, size, is_same, advance, last.map(|(s, _)| s))?;
            self.last = Some((counted, size));
        }
        self.show(target, size, text, scene.log);
        if counts {
            self.timer.mark(&self.gpu);
            self.timer.collect(&self.gpu);
        }
        self.check()?;
        Ok(counts)
    }

    fn count(
        &mut self,
        scene: &Scene,
        size: [u32; 2],
        is_same: bool,
        advance: bool,
        last: Option<Scene>,
    ) -> Result<(), Error> {
        let used = scene.points.div_ceil(BLOCK as u64);
        let keeps = scene.mode == Mode::BuildUp && is_same;
        let same_points = last.is_some_and(|l| {
            (l.shape, l.surface, l.mode, l.points, l.seed)
                == (
                    scene.shape,
                    scene.surface,
                    scene.mode,
                    scene.points,
                    scene.seed,
                )
        });
        // Each frame takes the blocks after the ones of the frame before. A
        // block is a random stream of its own, so no number is used twice.
        self.shown_block = match scene.mode {
            Mode::Stored => 0,
            // A new picture starts from the same points. So turning the shape
            // does not make the picture flicker.
            Mode::BuildUp => {
                if !keeps {
                    self.next_block = 0;
                }
                self.next_block
            }
            Mode::Live if same_points && !advance => self.shown_block,
            Mode::Live if same_points => self.next_block,
            Mode::Live => 0,
        };
        self.next_block = self.shown_block + used;
        self.total = scene.points + if keeps { self.total } else { 0 };

        // Not in the measured time: it happens once per shape.
        if scene.draw() == Draw::Direct {
            self.prepare_direct(scene);
        }
        self.timer.start(&self.gpu);
        if scene.draw() == Draw::Direct {
            self.cloud = Cloud::default();
            self.made = None;
        } else {
            self.make(scene)?;
        }
        self.timer.mark(&self.gpu);
        let view = self.view(scene, size);
        match scene.draw() {
            Draw::Direct => self.count_direct(scene, &view)?,
            Draw::Raster => self.count_raster(&view, size),
            Draw::Compute | Draw::Auto => self.count_stored(scene, &view),
        }
        self.timer.mark(&self.gpu);
        self.finish(keeps);
        Ok(())
    }

    fn canvas(&self) -> &Canvas {
        self.canvas.as_ref().expect("render makes it first")
    }

    fn view(&self, scene: &Scene, size: [u32; 2]) -> wgpu::Buffer {
        // The slice shows this part of the shape along the y axis.
        let half = 0.06 * scene.shape.half_size().y as f32;
        let view = View {
            rows: scene.camera.rows(scene.shape, size),
            slice: [0.0, 1.0, 0.0, if scene.slice { half } else { 0.0 }],
            size,
            point: scene.point_size(size),
            padding: 0,
        };
        self.uniform(bytemuck::bytes_of(&view))
    }

    fn uniform(&self, contents: &[u8]) -> wgpu::Buffer {
        self.buffer(contents, wgpu::BufferUsages::UNIFORM)
    }

    fn storage(&self, contents: &[u8]) -> wgpu::Buffer {
        self.buffer(contents, wgpu::BufferUsages::STORAGE)
    }

    fn buffer(&self, contents: &[u8], usage: wgpu::BufferUsages) -> wgpu::Buffer {
        let device = self.gpu.device();
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents,
            usage,
        })
    }

    /// Puts the points of the frame in memory, if they are not there already.
    fn make(&mut self, scene: &Scene) -> Result<(), Error> {
        let made = (
            scene.shape,
            scene.surface,
            scene.points,
            scene.seed,
            self.shown_block,
        );
        if self.made == Some(made) {
            return Ok(());
        }
        let has_room = self
            .made
            .take()
            .is_some_and(|m| (m.0.is_2d(), m.2) == (scene.shape.is_2d(), scene.points));
        if !has_room {
            self.cloud = Cloud::default();
            // The memory of the old points is free only after this.
            self.gpu.wait()?;
        }
        let (gpu, first_block) = (&self.gpu, self.shown_block);
        let result = with_shape!(scene.shape, self.cloud, |shape, points| {
            if !has_room {
                *points = allocate(gpu, scene.points)?;
            }
            fill(gpu, shape, points, scene, first_block)
        });
        result?;
        self.made = Some(made);
        Ok(())
    }

    /// Clears the counts of the last frame.
    fn clear(&self) {
        self.submit(|encoder| encoder.clear_buffer(&self.canvas().counts, 0, None));
    }

    fn submit(&self, work: impl FnOnce(&mut wgpu::CommandEncoder)) {
        let mut encoder = self
            .gpu
            .device()
            .create_command_encoder(&Default::default());
        work(&mut encoder);
        self.gpu.queue().submit([encoder.finish()]);
    }

    fn bind(
        &self,
        layout: &wgpu::BindGroupLayout,
        resources: &[wgpu::BindingResource<'_>],
    ) -> wgpu::BindGroup {
        let entries: Vec<_> = (0..)
            .zip(resources)
            .map(|(binding, resource)| wgpu::BindGroupEntry {
                binding,
                resource: resource.clone(),
            })
            .collect();
        let device = self.gpu.device();
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout,
            entries: &entries,
        })
    }

    /// Runs a counting shader once per piece, with its own first group.
    /// `parts` is the extra buffer of a polygon.
    fn dispatch_pieces<'a>(
        &self,
        pipeline: &wgpu::ComputePipeline,
        view: &wgpu::Buffer,
        per_group: u32,
        pieces: impl Iterator<Item = (&'a wgpu::Buffer, u32)>,
        parts: Option<&wgpu::Buffer>,
    ) {
        self.clear();
        let counts = &self.canvas().counts;
        let picture = self.bind(
            &pipeline.get_bind_group_layout(1),
            &[view.as_entire_binding(), counts.as_entire_binding()],
        );
        for (buffer, count) in pieces {
            let mut entries = vec![wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }];
            // The points crate uses binding 1 for its own output.
            entries.extend(parts.map(|parts| wgpu::BindGroupEntry {
                binding: 2,
                resource: parts.as_entire_binding(),
            }));
            let device = self.gpu.device();
            let points = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &pipeline.get_bind_group_layout(0),
                entries: &entries,
            });
            self.submit(|encoder| {
                let mut pass = encoder.begin_compute_pass(&Default::default());
                pass.set_pipeline(pipeline);
                pass.set_bind_group(0, &points, &[]);
                pass.set_bind_group(1, &picture, &[]);
                dispatch(&mut pass, count.div_ceil(per_group));
            });
        }
    }

    fn count_stored(&self, scene: &Scene, view: &wgpu::Buffer) {
        let pipeline = &self.stored[usize::from(!scene.shape.is_2d())];
        let buffers = self.cloud.buffers().into_iter();
        self.dispatch_pieces(pipeline, view, WORKGROUP, buffers, None);
    }

    /// Compiles the shader that makes and counts these points.
    fn prepare_direct(&mut self, scene: &Scene) {
        let kind = (scene.shape, scene.surface);
        let mut unused = Cloud::default();
        if !self.direct.contains_key(&kind) {
            let points = with_shape!(scene.shape, unused, |shape, _points| {
                embed::source(shape, scene.surface)
            });
            let count = include_str!("shaders/count.wgsl");
            let main = include_str!("shaders/direct.wgsl");
            let code = format!("{points}\n{count}\n{main}");
            let pipeline = compute(self.gpu.device(), scene.shape.text(), &code);
            self.direct.insert(kind, pipeline);
        }
    }

    fn count_direct(&self, scene: &Scene, view: &wgpu::Buffer) -> Result<(), Error> {
        let kind = (scene.shape, scene.surface);
        let mut unused = Cloud::default();
        let parts = with_shape!(scene.shape, unused, |shape, _points| {
            embed::parts(shape, scene.surface)
        })?;
        let parts = parts.map(|parts| self.storage(&parts));
        let mut block = self.shown_block;
        let mut buffers = Vec::new();
        for count in pieces(scene.points) {
            let params = with_shape!(scene.shape, unused, |shape, _points| {
                embed::params(shape, scene.surface, count, scene.seed, block)
            })?;
            buffers.push((self.uniform(&params), count));
            block += u64::from(count).div_ceil(BLOCK as u64);
        }
        self.dispatch_pieces(
            &self.direct[&kind],
            view,
            WORKGROUP * POINTS_PER_INVOCATION,
            buffers.iter().map(|(buffer, count)| (buffer, *count)),
            parts.as_ref(),
        );
        Ok(())
    }

    fn count_raster(&self, view: &wgpu::Buffer, size: [u32; 2]) {
        let canvas = self.canvas();
        let is_solid = !self.cloud.solid.is_empty();
        let pipeline = &self.raster[usize::from(is_solid)];
        let bindings = self.bind(
            &pipeline.get_bind_group_layout(0),
            &[view.as_entire_binding()],
        );
        let mut load = wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT);
        for (buffer, count) in self.cloud.buffers() {
            self.submit(|encoder| {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &canvas.drawn,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: mem::replace(&mut load, wgpu::LoadOp::Load),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    ..Default::default()
                });
                pass.set_pipeline(pipeline);
                pass.set_bind_group(0, &bindings, &[]);
                pass.set_vertex_buffer(0, buffer.slice(..));
                pass.draw(0..count, 0..1);
            });
        }
        let bindings = self.bind(
            &self.gather.get_bind_group_layout(0),
            &[
                wgpu::BindingResource::TextureView(&canvas.drawn),
                canvas.counts.as_entire_binding(),
            ],
        );
        self.submit(|encoder| {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&self.gather);
            pass.set_bind_group(0, &bindings, &[]);
            pass.dispatch_workgroups(size[0].div_ceil(16), size[1].div_ceil(16), 1);
        });
    }

    /// Adds the counts to the totals, and finds the mean for the colors.
    fn finish(&self, keeps: bool) {
        let canvas = self.canvas();
        let keep = self.uniform(bytemuck::bytes_of(&[u32::from(keeps), 0, 0, 0]));
        let add = self.bind(
            &self.add.get_bind_group_layout(0),
            &[
                canvas.counts.as_entire_binding(),
                canvas.totals.as_entire_binding(),
                canvas.parts.as_entire_binding(),
                keep.as_entire_binding(),
            ],
        );
        let measure = self.bind(
            &self.measure.get_bind_group_layout(0),
            &[
                canvas.parts.as_entire_binding(),
                self.summary.as_entire_binding(),
            ],
        );
        self.submit(|encoder| {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&self.add);
            pass.set_bind_group(0, &add, &[]);
            let pixels = canvas.size[0] * canvas.size[1];
            dispatch(&mut pass, pixels.div_ceil(WORKGROUP));
            pass.set_pipeline(&self.measure);
            pass.set_bind_group(0, &measure, &[]);
            pass.dispatch_workgroups(1, 1, 1);
        });
    }

    fn show(&self, target: &wgpu::TextureView, size: [u32; 2], text: &Text, log: bool) {
        // One space on each side of the words.
        let columns = text.lines.iter().map(|l| l.chars().count() + 2).max();
        let columns = columns.unwrap_or(1);
        // Letters that the font does not have become "?".
        let mut letters: Vec<u32> = Vec::new();
        for line in &text.lines {
            let known = line
                .chars()
                .map(|c| if c.is_ascii() { c as u32 } else { 63 });
            letters.push(32);
            letters.extend(known);
            letters.push(32);
            letters.resize(letters.len().next_multiple_of(columns), 0);
        }
        // A buffer cannot be empty.
        letters.push(0);
        let device = self.gpu.device();
        let letters = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("text"),
            contents: bytemuck::cast_slice(&letters),
            usage: wgpu::BufferUsages::STORAGE,
        });
        let look = self.uniform(bytemuck::bytes_of(&Look {
            size,
            converts: u32::from(self.format != self.format.remove_srgb_suffix()),
            is_log: u32::from(log),
            text: [columns as u32, text.lines.len() as u32],
            zoom: text.zoom.max(1),
            padding: 0,
        }));
        let bindings = self.bind(
            &self.show.get_bind_group_layout(0),
            &[
                look.as_entire_binding(),
                self.canvas().totals.as_entire_binding(),
                self.summary.as_entire_binding(),
                letters.as_entire_binding(),
                self.font.as_entire_binding(),
            ],
        );
        self.submit(|encoder| {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.show);
            pass.set_bind_group(0, &bindings, &[]);
            pass.draw(0..3, 0..1);
        });
    }

    fn new_canvas(&self, size: [u32; 2]) -> Canvas {
        let device = self.gpu.device();
        let pixels = u64::from(size[0]) * u64::from(size[1]);
        let buffer = |label, size| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::COPY_SRC
                    | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let drawn = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("drawn"),
            size: extent(size),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            texture_binding_view_dimension: None,
            format: self.raster_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        Canvas {
            size,
            counts: buffer("counts", pixels * 4),
            totals: buffer("totals", pixels * 8),
            parts: buffer("parts", pixels.div_ceil(u64::from(WORKGROUP)) * 16),
            drawn: drawn.create_view(&Default::default()),
        }
    }

    /// Copies the totals per pixel to normal memory, row by row.
    pub fn read_totals(&self) -> Result<Vec<u64>, Error> {
        let totals = &self.canvas().totals;
        Ok(bytemuck::pod_collect_to_vec(&self.read_buffer(totals)?))
    }

    fn read_buffer(&self, buffer: &wgpu::Buffer) -> Result<Vec<u8>, Error> {
        let copy = self.gpu.device().create_buffer(&wgpu::BufferDescriptor {
            label: Some("copy"),
            size: buffer.size(),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.submit(|encoder| encoder.copy_buffer_to_buffer(buffer, 0, &copy, 0, buffer.size()));
        copy.map_async(wgpu::MapMode::Read, .., |_| {});
        self.gpu.wait()?;
        self.check()?;
        let view = copy
            .get_mapped_range(..)
            .map_err(|e| ubiquitous_umbrella_gpu::Error::Gpu(e.to_string()))?;
        Ok(view.to_vec())
    }

    /// Draws one frame without a window.
    pub fn picture(
        &mut self,
        scene: &Scene,
        size: [u32; 2],
        text: &Text,
        advance: bool,
    ) -> Result<Picture, Error> {
        let texture = self.new_target(size);
        let view = texture.create_view(&Default::default());
        self.render(scene, &view, size, text, advance)?;
        // Each row of a copy starts at a multiple of 256 bytes.
        let row = (size[0] * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.gpu.device().create_buffer(&wgpu::BufferDescriptor {
            label: Some("picture"),
            size: u64::from(row) * u64::from(size[1]),
            usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.submit(|encoder| {
            encoder.copy_texture_to_buffer(
                texture.as_image_copy(),
                wgpu::TexelCopyBufferInfo {
                    buffer: &buffer,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(row),
                        rows_per_image: None,
                    },
                },
                extent(size),
            );
        });
        let bytes = self.read_buffer(&buffer)?;
        let rows = bytes.chunks_exact(row as usize);
        Ok(Picture {
            size,
            pixels: rows
                .flat_map(|r| &r[..size[0] as usize * 4])
                .copied()
                .collect(),
        })
    }

    /// A texture to draw on without a window.
    pub fn new_target(&self, size: [u32; 2]) -> wgpu::Texture {
        self.gpu.device().create_texture(&wgpu::TextureDescriptor {
            label: Some("target"),
            size: extent(size),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            texture_binding_view_dimension: None,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
    }
}

/// A picture in normal memory: 4 bytes per pixel, red first.
pub struct Picture {
    pub size: [u32; 2],
    pub pixels: Vec<u8>,
}

impl Picture {
    pub fn save(&self, path: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
        let file = std::io::BufWriter::new(std::fs::File::create(path)?);
        let mut encoder = png::Encoder::new(file, self.size[0], self.size[1]);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header()?.write_image_data(&self.pixels)?;
        Ok(())
    }
}

fn extent([width, height]: [u32; 2]) -> wgpu::Extent3d {
    wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    }
}

/// Starts workgroups in rows, because one direction has a limit of 65535.
fn dispatch(pass: &mut wgpu::ComputePass<'_>, groups: u32) {
    pass.dispatch_workgroups(groups.min(ROW), groups.div_ceil(ROW), 1);
}

fn compute(device: &wgpu::Device, name: &str, code: &str) -> wgpu::ComputePipeline {
    let module = shader(device, name, code);
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(name),
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    })
}

fn shader(device: &wgpu::Device, name: &str, code: &str) -> wgpu::ShaderModule {
    let code = format!("const ROW = {ROW}u;\nconst WORKGROUP = {WORKGROUP}u;\n{code}");
    let shader = wgpu::ShaderModuleDescriptor {
        label: Some(name),
        source: wgpu::ShaderSource::Wgsl(code.into()),
    };
    // The points crate explains why the loops have no extra counter.
    let checks = wgpu::ShaderRuntimeChecks {
        force_loop_bounding: false,
        ..wgpu::ShaderRuntimeChecks::checked()
    };
    // SAFETY: the shader must have no infinite loop. Each loop of this crate
    // counts up to a number that does not change while it runs.
    unsafe { device.create_shader_module_trusted(shader, checks) }
}

fn raster_pipeline(
    device: &wgpu::Device,
    dim: u64,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let module = shader(device, "raster", include_str!("shaders/raster.wgsl"));
    let one = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("raster"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vertex"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: dim * 4,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &[wgpu::VertexAttribute {
                    format: if dim == 2 {
                        wgpu::VertexFormat::Float32x2
                    } else {
                        wgpu::VertexFormat::Float32x3
                    },
                    offset: 0,
                    shader_location: 0,
                }],
            })],
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::PointList,
            ..Default::default()
        },
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fragment"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState {
                    color: one,
                    alpha: one,
                }),
                write_mask: wgpu::ColorWrites::RED,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

fn show_pipeline(device: &wgpu::Device, format: wgpu::TextureFormat) -> wgpu::RenderPipeline {
    let module = shader(device, "show", include_str!("shaders/show.wgsl"));
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("show"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vertex"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fragment"),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        multiview_mask: None,
        cache: None,
    })
}
