#[cfg(windows)]
fn main() {
    use image::codecs::ico::{IcoEncoder, IcoFrame};
    use std::{env, fs::File, path::PathBuf};

    println!("cargo:rerun-if-env-changed=WAKEY_INNO_PATH");
    let source = "../../docs/images/launcher.png";
    println!("cargo:rerun-if-changed={source}");
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("wakey.ico");
    let png = image::open(source).unwrap();
    let frames = [16, 24, 32, 48, 64, 128, 256].map(|size| {
        let rgba = png
            .resize_exact(size, size, image::imageops::FilterType::Lanczos3)
            .to_rgba8();
        IcoFrame::as_png(&rgba, size, size, image::ExtendedColorType::Rgba8).unwrap()
    });
    IcoEncoder::new(File::create(&path).unwrap())
        .encode_images(&frames)
        .unwrap();
    winresource::WindowsResource::new()
        .set_icon(path.to_str().unwrap())
        .set(
            "FileDescription",
            if env::var_os("WAKEY_INNO_PATH").is_some() {
                "Wakey Setup"
            } else {
                "Wakey"
            },
        )
        .set("ProductName", "Wakey")
        .compile()
        .unwrap();
}

#[cfg(not(windows))]
fn main() {}
