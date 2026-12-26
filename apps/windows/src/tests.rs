#[test]
fn dashboard_layouts() {
    use egui::{Context, RawInput, Rect, Theme, vec2};
    use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};

    let icon = crate::window::launcher_icon().unwrap();
    let out = std::env::var_os("WAKEY_RENDER_DIR").map(std::path::PathBuf::from);
    for (name, theme, width, height) in [
        ("dark", Theme::Dark, 984, 628),
        ("light", Theme::Light, 984, 628),
        ("compact", Theme::Dark, 796, 520),
    ] {
        let ctx = Context::default();
        ctx.set_theme(theme);
        let mut app = crate::app::App::new(&ctx, std::env::temp_dir(), &icon, true);
        let mut renderer = EguiSoftwareRender::new(ColorFieldOrder::Bgra);
        let mut pixels = vec![[0u8; 4]; width * height];
        for (page, bridge) in [("computer", false), ("bridge", true), ("settings", false)] {
            app.bridge_preview = bridge;
            app.settings = page == "settings";
            let mut controls = Vec::new();
            for pass in 0..3 {
                let input = RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(width as f32, height as f32),
                    )),
                    time: Some(
                        (pass
                            + if bridge {
                                3
                            } else if page == "settings" {
                                6
                            } else {
                                0
                            }) as f64
                            * 0.25,
                    ),
                    ..Default::default()
                };
                let output = ctx.run(input, |ctx| app.render(ctx));
                if pass == 2 {
                    for shape in &output.shapes {
                        if let egui::Shape::Text(t) = &shape.shape {
                            controls.push(t.galley.text().to_owned());
                        }
                    }
                }
                if out.is_some() {
                    let primitives = ctx.tessellate(output.shapes, output.pixels_per_point);
                    renderer.render(
                        &mut BufferMutRef::new(&mut pixels, width, height),
                        &primitives,
                        &output.textures_delta,
                        output.pixels_per_point,
                    );
                }
            }
            if page == "settings" {
                assert!(controls.iter().any(|s| s.contains("Wakey Agent")));
                assert!(
                    controls
                        .iter()
                        .any(|s| s.contains("Windows") || s.contains("sign-in"))
                );
            } else {
                assert!(!controls.iter().any(|s| s == "Startup" || s == "启动设置"));
                assert!(
                    controls.iter().any(|s| s == "LEGION16"),
                    "{page} {name} missing device"
                );
                assert!(
                    controls
                        .iter()
                        .any(|s| s == "Network details" || s == "网络信息")
                );
            }
            if let Some(dir) = &out {
                let data: Vec<u8> = pixels
                    .iter()
                    .flat_map(|&[b, g, r, _]| [r, g, b, 255])
                    .collect();
                image::save_buffer(
                    dir.join(format!("windows-{page}-{name}.png")),
                    &data,
                    width as u32,
                    height as u32,
                    image::ColorType::Rgba8,
                )
                .unwrap();
            }
        }
    }
}
