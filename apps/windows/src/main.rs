#![windows_subsystem = "windows"]
mod app;
mod config;
mod service;
#[cfg(test)]
mod tests;
mod widgets;

use app::App;
use eframe::egui::{self, Context, ViewportCommand};
use std::{env, path::PathBuf};

fn main() {
    let preview = env::args_os().nth(1).is_some_and(|arg| arg == "--ui-smoke");
    let run = std::panic::catch_unwind(|| launch(preview));
    let error = match run {
        Ok(Ok(())) => return,
        Ok(Err(error)) => error,
        Err(_) => {
            "Wakey could not open the window. Check the graphics driver and DirectX 12 support."
                .to_owned()
        }
    };
    eprintln!("{error}");
    #[cfg(windows)]
    if !preview {
        rfd::MessageDialog::new()
            .set_title("Wakey")
            .set_level(rfd::MessageLevel::Error)
            .set_description(error)
            .show();
    }
    std::process::exit(1);
}

fn directory() -> PathBuf {
    env::current_exe()
        .expect("Cannot locate Wakey.exe")
        .parent()
        .unwrap()
        .to_path_buf()
}

fn launch(preview: bool) -> Result<(), String> {
    let dir = directory();
    let icon =
        eframe::icon_data::from_png_bytes(include_bytes!("../../../docs/images/launcher.png"))
            .map_err(|e| e.to_string())?;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(icon.clone())
            .with_inner_size([924., 678.])
            .with_min_inner_size([776., 520.]),
        centered: true,
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "Wakey",
        options,
        Box::new(move |cc| Ok(Box::new(App::new(&cc.egui_ctx, dir, &icon, preview)))),
    )
    .map_err(|e| e.to_string())
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.render(ctx);
        if self.preview {
            ctx.request_repaint();
            if self
                .capture_at
                .is_some_and(|at| ctx.cumulative_frame_nr() >= at)
            {
                self.capture_at = None;
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
            }
            if let Some(image) = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            }) {
                let pixels: Vec<u8> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                image::save_buffer(
                    directory().join(if self.bridge_preview {
                        "wakey-bridge.png"
                    } else {
                        "wakey-window.png"
                    }),
                    &pixels,
                    image.width() as u32,
                    image.height() as u32,
                    image::ColorType::Rgba8,
                )
                .unwrap();
                if self.bridge_preview {
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                } else {
                    self.bridge_preview = true;
                    self.capture_at = Some(ctx.cumulative_frame_nr() + 4);
                    ctx.request_repaint();
                }
            }
        }
    }
}
