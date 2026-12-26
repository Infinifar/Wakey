#![windows_subsystem = "windows"]
mod app;
mod login;
use wakey_desktop_core::{config, service};
#[cfg(test)]
mod tests;
mod widgets;
mod window;

use std::{env, path::PathBuf};

fn main() {
    let preview = env::args_os().nth(1).is_some_and(|arg| arg == "--ui-smoke");
    let run = std::panic::catch_unwind(|| window::launch(preview));
    let error = match run {
        Ok(Ok(())) => return,
        Ok(Err(error)) => error.to_string(),
        Err(_) => "Wakey could not open the desktop window.".to_owned(),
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
