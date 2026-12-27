//! Measures how long the GPU works on each part of a frame.

use std::sync::mpsc;

use ubiquitous_umbrella_gpu::{wgpu, Gpu};

/// The start, and the ends of: making, counting, showing.
const MARKS: u32 = 4;
const BYTES: u64 = MARKS as u64 * 8;

/// Milliseconds of one frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Times {
    /// Making the points. 0 when they are made and counted at once.
    pub making: f64,
    pub counting: f64,
    /// Colors and text.
    pub showing: f64,
}

impl Times {
    pub fn total(&self) -> f64 {
        self.making + self.counting + self.showing
    }
}

/// Reads the clock of the GPU. The answer comes some frames later, so the
/// CPU does not have to wait.
pub struct Timer {
    parts: Option<Parts>,
    latest: Option<Times>,
}

struct Parts {
    queries: wgpu::QuerySet,
    resolved: wgpu::Buffer,
    copy: wgpu::Buffer,
    /// Milliseconds per tick of the clock.
    tick: f64,
    /// Next mark of the frame. `None` when this frame is not measured.
    next: Option<u32>,
    /// Present while the copy is on its way.
    ready: Option<mpsc::Receiver<bool>>,
}

impl Timer {
    pub fn new(gpu: &Gpu) -> Self {
        let device = gpu.device();
        let has_clock = device.features().contains(wgpu::Features::TIMESTAMP_QUERY);
        let buffer = |usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("times"),
                size: BYTES,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let parts = has_clock.then(|| Parts {
            queries: device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("times"),
                ty: wgpu::QueryType::Timestamp,
                count: MARKS,
            }),
            resolved: buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            copy: buffer(wgpu::BufferUsages::MAP_READ),
            tick: f64::from(gpu.queue().get_timestamp_period()) / 1e6,
            next: None,
            ready: None,
        });
        Self {
            parts,
            latest: None,
        }
    }

    /// Starts a frame. It is not measured if the last answer is not back.
    pub fn start(&mut self, gpu: &Gpu) {
        if let Some(parts) = &mut self.parts {
            parts.next = parts.ready.is_none().then_some(0);
        }
        self.mark(gpu);
    }

    /// Writes the time when all the work before this is done.
    pub fn mark(&mut self, gpu: &Gpu) {
        let Some(parts) = &mut self.parts else { return };
        let Some(index) = parts.next else { return };
        let mut encoder = gpu.device().create_command_encoder(&Default::default());
        // The end of an empty pass. The start of a pass may be written before
        // the earlier work is done.
        drop(encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: None,
            timestamp_writes: Some(wgpu::ComputePassTimestampWrites {
                query_set: &parts.queries,
                beginning_of_pass_write_index: None,
                end_of_pass_write_index: Some(index),
            }),
        }));
        gpu.queue().submit([encoder.finish()]);
        parts.next = Some(index + 1);
    }

    /// Asks for the marks of the frame.
    pub fn collect(&mut self, gpu: &Gpu) {
        let Some(parts) = &mut self.parts else { return };
        if parts.next.take() != Some(MARKS) {
            return;
        }
        let mut encoder = gpu.device().create_command_encoder(&Default::default());
        encoder.resolve_query_set(&parts.queries, 0..MARKS, &parts.resolved, 0);
        encoder.copy_buffer_to_buffer(&parts.resolved, 0, &parts.copy, 0, BYTES);
        gpu.queue().submit([encoder.finish()]);
        let (sender, receiver) = mpsc::channel();
        parts
            .copy
            .map_async(wgpu::MapMode::Read, .., move |result| {
                // The receiver is gone only when the viewer closes.
                let _ = sender.send(result.is_ok());
            });
        parts.ready = Some(receiver);
    }

    /// The newest times that are back.
    pub fn read(&mut self, device: &wgpu::Device) -> Option<Times> {
        // An error here also stops the next frame, which reports it.
        let _ = device.poll(wgpu::PollType::Poll);
        if let Some(parts) = &mut self.parts {
            let answer = parts.ready.as_ref().and_then(|r| r.try_recv().ok());
            if let Some(is_good) = answer {
                parts.ready = None;
                if is_good {
                    self.latest = parts.times().or(self.latest);
                    parts.copy.unmap();
                }
            }
        }
        self.latest
    }
}

impl Parts {
    fn times(&self) -> Option<Times> {
        let view = self.copy.get_mapped_range(..).ok()?;
        let marks: Vec<u64> = bytemuck::pod_collect_to_vec(&view);
        let between = |i: usize| marks[i + 1].saturating_sub(marks[i]) as f64 * self.tick;
        Some(Times {
            making: between(0),
            counting: between(1),
            showing: between(2),
        })
    }
}
