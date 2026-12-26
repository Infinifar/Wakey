#![windows_subsystem = "windows"]
mod app;
mod login;
use wakey_desktop_core::{config, service};
#[cfg(test)]
mod tests;
mod widgets;
mod window;

use app::App;

impl App {
    fn viewport() -> egui::ViewportBuilder {
        egui::ViewportBuilder::default()
            .with_title("Wakey")
            .with_inner_size([984., 628.])
            .with_min_inner_size([796., 520.])
    }

    fn can_close(&self) -> bool {
        true
    }

    fn capture(&mut self, _: &egui::Context, frame: u64) -> &'static str {
        self.bridge_preview = true;
        if frame == 4 {
            "wakey-window.png"
        } else {
            "wakey-bridge.png"
        }
    }
}

fn main() {
    window::run(
        std::env::args_os()
            .nth(1)
            .is_some_and(|arg| arg == "--ui-smoke"),
    );
}
