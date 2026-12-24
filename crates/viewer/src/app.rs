//! The window, the mouse and the keys.

use std::{
    collections::VecDeque,
    sync::Arc,
    time::{Duration, Instant},
};

use glam::DVec2;
use ubiquitous_umbrella_gpu::wgpu;
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{ElementState, MouseButton, MouseScrollDelta, StartCause, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, ModifiersState, NamedKey},
    window::{Window, WindowId},
};

use crate::{
    camera::Camera,
    cli::Options,
    render::{find_gpu, new_instance, Draw, Error, Mode, Renderer, Scene, Text, MOST_POINTS},
    shape::ShapeName,
    text::{describe, Facts, KEYS},
};

type AnyError = Box<dyn std::error::Error>;

/// Shows the window until it is closed.
pub fn run(options: &Options) -> Result<(), AnyError> {
    let events = EventLoop::new()?;
    let mut app = App {
        scene: options.scene(),
        good: None,
        options: options.clone(),
        paused: options.paused,
        shows_keys: false,
        notice: None,
        open: None,
        failure: None,
        mouse: Mouse::default(),
        speed: Speed::default(),
        lines: Vec::new(),
        written: None,
        redraw_at: None,
        started: Instant::now(),
    };
    events.run_app(&mut app)?;
    match app.failure {
        None => Ok(()),
        Some(error) => Err(error),
    }
}

struct App {
    scene: Scene,
    /// The last scene that the GPU could draw.
    good: Option<Scene>,
    options: Options,
    paused: bool,
    shows_keys: bool,
    /// A problem to show over the picture.
    notice: Option<String>,
    open: Option<Open>,
    /// Why the window closed by itself.
    failure: Option<AnyError>,
    mouse: Mouse,
    speed: Speed,
    /// The text of the last frame, and when it was written.
    lines: Vec<String>,
    written: Option<Instant>,
    /// When to draw a picture that stands still once more.
    redraw_at: Option<Instant>,
    started: Instant,
}

/// The parts that exist while the window is open.
struct Open {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
}

#[derive(Default)]
struct Mouse {
    at: DVec2,
    left: bool,
    right: bool,
    keys: ModifiersState,
}

/// The times of the last frames.
#[derive(Default)]
struct Speed {
    recent: VecDeque<Instant>,
    /// Milliseconds between frames, for `--seconds`.
    all: Vec<f64>,
}

impl Speed {
    fn add(&mut self) {
        let now = Instant::now();
        if let Some(last) = self.recent.back() {
            self.all.push((now - *last).as_secs_f64() * 1e3);
        }
        self.recent.push_back(now);
        while now - self.recent[0] > Duration::from_secs(1) {
            self.recent.pop_front();
        }
    }

    fn per_second(&self) -> Option<f64> {
        let time = (*self.recent.back()? - *self.recent.front()?).as_secs_f64();
        (time > 0.0).then(|| (self.recent.len() - 1) as f64 / time)
    }
}

impl Open {
    fn new(events: &ActiveEventLoop, options: &Options) -> Result<Self, AnyError> {
        let [width, height] = options.size;
        let window = Window::default_attributes()
            .with_title("Umbrella viewer")
            .with_inner_size(PhysicalSize::new(width, height));
        let window = Arc::new(events.create_window(window)?);
        let instance = new_instance();
        let surface = instance.create_surface(window.clone())?;
        let (adapter, device, queue) = find_gpu(&instance, Some(&surface))?;
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("the GPU cannot draw in this window")?;
        // The colors are plain screen colors, so use a format that does not
        // convert them, if there is one.
        let formats = surface.get_capabilities(&adapter).formats;
        let plain = config.format.remove_srgb_suffix();
        if formats.contains(&plain) {
            config.format = plain;
        }
        config.present_mode = if options.no_vsync {
            wgpu::PresentMode::AutoNoVsync
        } else {
            wgpu::PresentMode::AutoVsync
        };
        surface.configure(&device, &config);
        let renderer = Renderer::new(device, queue, config.format)?;
        Ok(Self {
            window,
            surface,
            config,
            renderer,
        })
    }

    fn size(&self) -> [u32; 2] {
        [self.config.width, self.config.height]
    }

    fn resize(&mut self, size: PhysicalSize<u32>) {
        // A hidden window can have no size.
        if size.width > 0 && size.height > 0 {
            self.config.width = size.width;
            self.config.height = size.height;
            self.configure();
        }
    }

    fn configure(&self) {
        let device = self.renderer.gpu().device();
        self.surface.configure(device, &self.config);
    }
}

impl App {
    fn is_moving(&self) -> bool {
        self.scene.mode != Mode::Stored && !self.paused
    }

    fn draw(&mut self) -> Result<(), AnyError> {
        let is_moving = self.is_moving();
        let Some(open) = &mut self.open else {
            return Ok(());
        };
        use wgpu::CurrentSurfaceTexture as Frame;
        let frame = match open.surface.get_current_texture() {
            Frame::Success(frame) => frame,
            Frame::Suboptimal(_) | Frame::Outdated | Frame::Lost => {
                open.configure();
                open.window.request_redraw();
                return Ok(());
            }
            Frame::Timeout | Frame::Occluded => {
                open.window.request_redraw();
                return Ok(());
            }
            Frame::Validation => return Err("the window cannot show pictures".into()),
        };
        // Numbers that change in each frame are hard to read.
        let is_old = self
            .written
            .is_none_or(|w| w.elapsed() > Duration::from_millis(250));
        if is_old || !is_moving {
            let facts = Facts {
                total: open.renderer.total(),
                speed: self.speed.per_second().filter(|_| is_moving),
                times: open.renderer.times(),
                paused: self.paused,
            };
            self.lines = describe(&self.scene, &facts);
            open.window.set_title(&format!(
                "{} - Umbrella viewer",
                self.lines[..3].join(" - ")
            ));
            self.lines.extend(self.notice.clone());
            if self.shows_keys {
                self.lines.push(String::new());
                self.lines.extend(KEYS.map(String::from));
            } else {
                self.lines.push("H: keys".into());
            }
            self.written = Some(Instant::now());
        }
        let text = Text {
            lines: self.lines.clone(),
            zoom: (open.window.scale_factor() * 1.5).round() as u32,
        };
        let view = frame.texture.create_view(&Default::default());
        let size = open.size();
        let result = open
            .renderer
            .render(&self.scene, &view, size, &text, is_moving);
        let counted = match (result, self.good) {
            (Ok(counted), _) => counted,
            // Go back to what worked, and say why.
            (Err(error @ Error::TooLittleMemory { .. }), Some(good)) => {
                self.notice = Some(error.to_string());
                self.scene = good;
                self.written = None;
                drop(frame);
                open.window.request_redraw();
                return Ok(());
            }
            (Err(error), _) => return Err(error.into()),
        };
        self.good = Some(self.scene);
        // With this, a window that nobody sees waits instead of drawing.
        open.window.pre_present_notify();
        open.renderer.gpu().queue().present(frame);
        if is_moving {
            self.speed.add();
            open.window.request_redraw();
        } else if counted {
            // The GPU time of this frame comes later. Then write it once.
            self.redraw_at = Some(Instant::now() + Duration::from_millis(150));
        }
        Ok(())
    }

    /// Starts again after a change of the scene.
    fn changed(&mut self) {
        self.written = None;
        if let Some(open) = &self.open {
            open.window.request_redraw();
        }
    }

    fn use_key(&mut self, key: &Key, events: &ActiveEventLoop) {
        let scene = &mut self.scene;
        let size = self.open.as_ref().map_or([1, 1], Open::size);
        let is_flat = scene.shape.is_flat();
        let mut arrow = |x: f64, y: f64| {
            let by = DVec2::new(x, y);
            if is_flat {
                scene.camera.slide(by * 40.0, scene.shape, size);
            } else {
                scene.camera.turn(by * 20.0);
            }
        };
        match key.as_ref() {
            Key::Named(NamedKey::Escape) | Key::Character("q" | "Q") => return events.exit(),
            Key::Named(NamedKey::ArrowLeft) => arrow(-1.0, 0.0),
            Key::Named(NamedKey::ArrowRight) => arrow(1.0, 0.0),
            Key::Named(NamedKey::ArrowUp) => arrow(0.0, -1.0),
            Key::Named(NamedKey::ArrowDown) => arrow(0.0, 1.0),
            Key::Named(NamedKey::Space) => {
                self.paused = !self.paused;
                self.speed.recent.clear();
            }
            Key::Character(letter) => match letter {
                "1" => scene.mode = Mode::Stored,
                "2" => scene.mode = Mode::Live,
                "3" => scene.mode = Mode::BuildUp,
                "s" | "S" => {
                    let all = ShapeName::ALL;
                    let at = all.iter().position(|s| *s == scene.shape).unwrap_or(0);
                    let step = if letter == "s" { 1 } else { all.len() - 1 };
                    scene.shape = all[(at + step) % all.len()];
                    scene.camera = Camera::usual(scene.shape, scene.slice);
                }
                "b" | "B" => scene.surface = !scene.surface,
                "x" | "X" if scene.can_slice() => {
                    scene.slice = !scene.slice;
                    scene.camera = Camera::usual(scene.shape, scene.slice);
                }
                "+" | "=" => scene.points = more(scene.points).min(MOST_POINTS),
                "-" | "_" => scene.points = fewer(scene.points),
                "0" => scene.camera = Camera::usual(scene.shape, scene.slice),
                "n" | "N" => scene.seed = scene.seed.wrapping_add(1),
                "l" | "L" => scene.log = !scene.log,
                "d" | "D" => {
                    scene.draw = match scene.draw {
                        Draw::Auto => Draw::Direct,
                        Draw::Direct => Draw::Compute,
                        Draw::Compute => Draw::Raster,
                        Draw::Raster => Draw::Auto,
                    }
                }
                "h" | "H" => self.shows_keys = !self.shows_keys,
                _ => return,
            },
            _ => return,
        }
        self.notice = None;
        self.changed();
    }

    fn move_mouse(&mut self, to: DVec2) {
        let by = to - self.mouse.at;
        self.mouse.at = to;
        if !self.mouse.left && !self.mouse.right {
            return;
        }
        let Some(open) = &self.open else { return };
        let scene = &mut self.scene;
        let slides = self.mouse.right || self.mouse.keys.shift_key() || scene.shape.is_flat();
        if slides {
            scene.camera.slide(by, scene.shape, open.size());
        } else {
            scene.camera.turn(by);
        }
        self.changed();
    }

    /// Prints the speed, for `--seconds`.
    fn report(&mut self) {
        let Some(open) = &mut self.open else { return };
        let mut times = std::mem::take(&mut self.speed.all);
        // The first frames wait for the window to appear.
        times.drain(..times.len() / 4);
        times.sort_by(f64::total_cmp);
        let screen = open
            .window
            .current_monitor()
            .and_then(|m| m.refresh_rate_millihertz())
            .map_or("unknown".into(), |r| format!("{:.2}", f64::from(r) / 1e3));
        println!("Window: {:?}, screen: {screen} Hz", open.size());
        println!("{}", self.lines.join("\n"));
        if !times.is_empty() {
            let at = |share: usize| times[(times.len() - 1) * share / 100];
            println!(
                "{} frames measured, ms between frames: median {:.2}, slowest 10 % {:.2}, slowest 1 % {:.2}",
                times.len(),
                at(50),
                at(90),
                at(99)
            );
        }
    }
}

/// The next number in 1, 2, 5, 10, 20, 50 and so on.
fn more(points: u64) -> u64 {
    let unit = 10u64.pow(points.max(1).ilog10());
    [2, 5, 10]
        .map(|step| step * unit)
        .into_iter()
        .find(|next| *next > points)
        .unwrap_or(points)
}

fn fewer(points: u64) -> u64 {
    let unit = 10u64.pow(points.max(1).ilog10());
    [5 * unit, 2 * unit, unit, unit / 2]
        .into_iter()
        .find(|next| *next < points)
        .unwrap_or(1)
        .max(1)
}

impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.open.is_some() {
            return;
        }
        match Open::new(events, &self.options) {
            Ok(open) => {
                open.window.request_redraw();
                self.open = Some(open);
                self.started = Instant::now();
            }
            Err(error) => {
                self.failure = Some(error);
                events.exit();
            }
        }
    }

    fn new_events(&mut self, _events: &ActiveEventLoop, cause: StartCause) {
        if matches!(cause, StartCause::ResumeTimeReached { .. }) && self.redraw_at.take().is_some()
        {
            self.changed();
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        let end = self.options.seconds.map(Duration::from_secs_f64);
        let end = end.map(|seconds| self.started + seconds);
        if end.is_some_and(|end| Instant::now() >= end) {
            self.report();
            return events.exit();
        }
        // Sleep until something happens.
        events.set_control_flow(match self.redraw_at.into_iter().chain(end).min() {
            Some(time) => ControlFlow::WaitUntil(time),
            None => ControlFlow::Wait,
        });
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(size) => {
                if let Some(open) = &mut self.open {
                    open.resize(size);
                }
                self.changed();
            }
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.draw() {
                    self.failure = Some(error);
                    events.exit();
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                self.use_key(&event.logical_key, events);
            }
            WindowEvent::ModifiersChanged(keys) => self.mouse.keys = keys.state(),
            WindowEvent::MouseInput { state, button, .. } => {
                let is_down = state == ElementState::Pressed;
                match button {
                    MouseButton::Left => self.mouse.left = is_down,
                    MouseButton::Right | MouseButton::Middle => self.mouse.right = is_down,
                    _ => {}
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.move_mouse(DVec2::new(position.x, position.y));
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let lines = match delta {
                    MouseScrollDelta::LineDelta(_, y) => f64::from(y),
                    MouseScrollDelta::PixelDelta(by) => by.y / 40.0,
                };
                self.scene.camera.zoom_by(1.15f64.powf(lines));
                self.changed();
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{fewer, more};

    #[test]
    fn points_change_in_round_steps() {
        let mut points = 1;
        for next in [2, 5, 10, 20, 50, 100] {
            points = more(points);
            assert_eq!(points, next);
        }
        for next in [50, 20, 10, 5, 2, 1, 1] {
            points = fewer(points);
            assert_eq!(points, next);
        }
        assert_eq!((more(3000), fewer(3000)), (5000, 2000));
    }
}
