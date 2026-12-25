//! Render egui into a software buffer. On Windows, softbuffer presents it via GDI.
use crate::{app::App, directory};
use egui::{Context, ViewportId};
use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
use std::{num::NonZeroU32, sync::Arc, time::Instant};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub(crate) fn launcher_icon() -> image::ImageResult<egui::IconData> {
    let png =
        image::load_from_memory(include_bytes!("../../../docs/images/launcher.png"))?.into_rgba8();
    Ok(egui::IconData {
        width: png.width(),
        height: png.height(),
        rgba: png.into_raw(),
    })
}

struct Desktop {
    window: Arc<Window>,
    surface: softbuffer::Surface<Arc<Window>, Arc<Window>>,
    renderer: EguiSoftwareRender,
    input: egui_winit::State,
    ctx: Context,
    app: App,
    repaint: Option<Instant>,
}

impl Desktop {
    fn new(events: &ActiveEventLoop, preview: bool) -> Result<Self> {
        let ctx = Context::default();
        let icon = launcher_icon()?;
        let viewport = egui::ViewportBuilder::default()
            .with_title("Wakey")
            .with_icon(icon.clone())
            .with_inner_size([984., 628.])
            .with_min_inner_size([796., 520.]);
        let window = Arc::new(egui_winit::create_window(&ctx, events, &viewport)?);
        let display = softbuffer::Context::new(window.clone())?;
        let surface = softbuffer::Surface::new(&display, window.clone())?;
        let input = egui_winit::State::new(
            ctx.clone(),
            ViewportId::ROOT,
            &*window,
            Some(window.scale_factor() as f32),
            window.theme(),
            None,
        );
        let app = App::new(&ctx, directory(), &icon, preview);
        window.request_redraw();
        Ok(Self {
            window,
            surface,
            input,
            ctx,
            app,
            repaint: None,
            renderer: EguiSoftwareRender::new(ColorFieldOrder::Bgra).with_caching(true),
        })
    }

    fn draw(&mut self, events: &ActiveEventLoop) -> Result<()> {
        let size = self.window.inner_size();
        self.repaint = None;
        let (Some(width), Some(height)) =
            (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            return Ok(()); // minimized
        };
        self.surface.resize(width, height)?;
        let mut input = self.input.take_egui_input(&self.window);
        egui_winit::update_viewport_info(
            input.viewports.entry(ViewportId::ROOT).or_default(),
            &self.ctx,
            &self.window,
            self.ctx.cumulative_frame_nr() == 0,
        );
        let output = self.ctx.run(input, |ctx| self.app.render(ctx));
        self.input
            .handle_platform_output(&self.window, output.platform_output);
        let primitives = self.ctx.tessellate(output.shapes, output.pixels_per_point);
        let mut buffer = self.surface.buffer_mut()?;
        let bytes: &mut [[u8; 4]] = bytemuck::cast_slice_mut(&mut buffer);
        self.renderer.render(
            &mut BufferMutRef::new(bytes, size.width as usize, size.height as usize),
            &primitives,
            &output.textures_delta,
            output.pixels_per_point,
        );

        // The CI smoke test reads exactly the pixels sent to the native window.
        if self.app.preview {
            let frame = self.ctx.cumulative_frame_nr();
            if matches!(frame, 4 | 8) {
                let rgba: Vec<u8> = bytes
                    .iter()
                    .flat_map(|&[b, g, r, _]| [r, g, b, 255])
                    .collect();
                let filename = if frame == 4 {
                    "wakey-window.png"
                } else {
                    "wakey-bridge.png"
                };
                image::save_buffer(
                    directory().join(filename),
                    &rgba,
                    size.width,
                    size.height,
                    image::ColorType::Rgba8,
                )?;
                self.app.bridge_preview = true;
            }
            if frame >= 8 {
                events.exit();
            } else {
                self.window.request_redraw();
            }
        }
        buffer.present()?;
        if let Some(root) = output.viewport_output.get(&ViewportId::ROOT) {
            self.repaint = Instant::now().checked_add(root.repaint_delay);
        }
        Ok(())
    }
}

struct Session {
    preview: bool,
    desktop: Option<Desktop>,
    result: Result<()>,
}

impl ApplicationHandler for Session {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.desktop.is_none() {
            match Desktop::new(events, self.preview) {
                Ok(desktop) => self.desktop = Some(desktop),
                Err(e) => {
                    self.result = Err(e);
                    events.exit();
                }
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(view) = &mut self.desktop else {
            return;
        };
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::RedrawRequested => {
                if let Err(e) = view.draw(events) {
                    self.result = Err(e);
                    events.exit();
                }
            }
            _ => {
                if view.input.on_window_event(&view.window, &event).repaint {
                    view.window.request_redraw();
                }
            }
        }
    }

    // Sleep between input events and scheduled service updates instead of spinning on the CPU.
    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        let Some(view) = &mut self.desktop else {
            return;
        };
        events.set_control_flow(ControlFlow::Wait);
        if let Some(t) = view.repaint {
            if t > Instant::now() {
                events.set_control_flow(ControlFlow::WaitUntil(t));
            } else {
                view.repaint = None;
                view.window.request_redraw();
            }
        }
    }
}

pub fn launch(preview: bool) -> Result<()> {
    let mut session = Session {
        preview,
        desktop: None,
        result: Ok(()),
    };
    EventLoop::new()?.run_app(&mut session)?;
    session.result
}
