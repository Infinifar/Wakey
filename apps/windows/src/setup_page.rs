//! Single-page setup. All platform changes are delegated to the same Inno package as silent installs.
use crate::{
    Options, invoke,
    widgets::{Palette, area, configure_style, focus, hit, icon, label, pill, tool},
};
use egui::{
    Align2, Color32 as Color, Context, FontId, Frame, Pos2, Rect, Stroke, Theme, Ui,
    ViewportCommand as Cmd, pos2, vec2,
};
use std::{path::PathBuf, sync::mpsc, time::Duration};

#[derive(Clone, Copy, PartialEq)]
enum Lang {
    En,
    Zh,
    Tw,
}

impl Lang {
    fn get(self, zh: &'static str, tw: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::En => en,
            Self::Zh => zh,
            Self::Tw => tw,
        }
    }

    fn initial(chinese: bool, preview: bool) -> Self {
        if !chinese {
            return Self::En;
        }
        if preview {
            return Self::Zh;
        }
        let language = std::env::args_os()
            .filter_map(|a| a.into_string().ok())
            .find_map(|a| a.to_lowercase().strip_prefix("/lang=").map(str::to_owned));
        #[cfg(windows)]
        let language = language.or_else(|| {
            use winreg::{RegKey, enums::HKEY_CURRENT_USER};
            RegKey::predef(HKEY_CURRENT_USER)
                .open_subkey(r"Control Panel\International")
                .and_then(|key| key.get_value::<String, _>("LocaleName"))
                .ok()
        });
        match language.unwrap_or_default().to_lowercase().as_str() {
            "tw" | "zh-tw" | "zh-hk" | "zh-mo" | "zh-hant" => Self::Tw,
            s if s.starts_with("zh") => Self::Zh,
            _ => Self::En,
        }
    }
}

pub(crate) struct App {
    pub preview: bool,
    scene: egui::TextureHandle,
    logo: egui::TextureHandle,
    lang: Lang,
    chinese: bool,
    options: Options,
    status: Status,
}

enum Status {
    Ready,
    InvalidPath,
    Installing(mpsc::Receiver<std::io::Result<i32>>),
    Failed(i32),
    Installed,
    LaunchError,
}

fn heading(ui: &Ui, origin: Pos2, text: &str, size: f32, color: Color) {
    ui.painter().text(
        origin,
        Align2::LEFT_CENTER,
        text,
        FontId::new(size, egui::FontFamily::Name("heading".into())),
        color,
    );
}

fn paragraph(ui: &Ui, origin: Pos2, text: &str, color: Color) {
    let p = ui.painter();
    let lines = p.layout(text.into(), FontId::proportional(15.), color, 398.);
    p.galley(origin, lines, color);
}

fn primary(ui: &mut Ui, rect: Rect, text: &str, c: Palette) -> bool {
    let r = hit(ui, rect, text);
    let hover = if r.is_pointer_button_down_on() {
        0.16
    } else if r.hovered() {
        0.08
    } else {
        0.
    };
    let bg = c.primary.lerp_to_gamma(c.on_primary, hover);
    ui.painter().rect_filled(rect, 26., bg);
    let font = FontId::new(16., egui::FontFamily::Name("heading".into()));
    ui.painter().text(
        rect.center() - vec2(13., 0.),
        Align2::CENTER_CENTER,
        text,
        font,
        c.on_primary,
    );
    icon(
        ui.painter(),
        rect.right_center() - vec2(28., 0.),
        "next",
        20.,
        c.on_primary,
    );
    if r.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(3.),
            28.,
            Stroke::new(1.5, c.primary),
            egui::StrokeKind::Inside,
        );
    }
    r.clicked()
}

fn option(ui: &mut Ui, rect: Rect, symbol: &str, text: &str, enabled: bool, on: &mut bool) {
    let c = Palette::of(ui);
    let mut r = ui.interact(
        rect,
        ui.id().with(symbol),
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    if enabled {
        r = r.on_hover_cursor(egui::CursorIcon::PointingHand);
        if r.clicked() {
            *on = !*on;
            r.mark_changed();
        }
    }
    r.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, enabled, *on || !enabled, text)
    });
    let t = ui.ctx().animate_bool_with_time(r.id, *on, 0.14);
    let p = ui.painter();
    if enabled && r.hovered() {
        p.rect_filled(rect, 17., c.inset);
    }
    icon(
        p,
        rect.left_center() + vec2(28., 0.),
        symbol,
        22.,
        c.primary,
    );
    label(
        ui,
        rect.left_center() + vec2(53., 0.),
        text,
        15.,
        if enabled { c.ink } else { c.muted },
    );
    if enabled {
        let track = Rect::from_center_size(rect.right_center() - vec2(41., 0.), vec2(46., 27.));
        p.rect_filled(track, 14., c.inset.lerp_to_gamma(c.primary, t));
        p.rect_stroke(
            track,
            14.,
            Stroke::new(1.5, c.muted.lerp_to_gamma(c.primary, t)),
            egui::StrokeKind::Inside,
        );
        p.circle_filled(
            track.left_center() + vec2(13.5 + 19. * t, 0.),
            7.5 + 2.5 * t,
            c.muted.lerp_to_gamma(c.on_primary, t),
        );
        focus(ui, &r, 17.);
    } else {
        icon(
            p,
            rect.right_center() - vec2(41., 0.),
            "check",
            22.,
            c.green,
        );
    }
}

impl App {
    pub fn viewport() -> egui::ViewportBuilder {
        egui::ViewportBuilder::default()
            .with_title("Wakey Setup")
            .with_inner_size([800., 510.])
            .with_decorations(false)
            .with_resizable(false)
    }

    pub fn new(ctx: &Context, _: PathBuf, icon: &egui::IconData, preview: bool) -> Self {
        let chinese = configure_style(ctx, true);
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        if preview {
            ctx.set_theme(Theme::Light);
        }
        let pixels =
            image::load_from_memory(include_bytes!("../../../deploy/desktop/setup-scenes.png"))
                .expect("Invalid setup artwork")
                .into_rgba8();
        let scene = ctx.load_texture(
            "day-night",
            egui::ColorImage::from_rgba_unmultiplied(
                [pixels.width() as usize, pixels.height() as usize],
                &pixels,
            ),
            egui::TextureOptions::LINEAR,
        );
        let icon = image::RgbaImage::from_raw(icon.width, icon.height, icon.rgba.clone()).unwrap();
        let size = (30. * ctx.pixels_per_point()).round().max(30.) as u32;
        let small =
            image::imageops::resize(&icon, size, size, image::imageops::FilterType::Lanczos3);
        let logo = ctx.load_texture(
            "logo",
            egui::ColorImage::from_rgba_unmultiplied([size as usize, size as usize], &small),
            egui::TextureOptions::LINEAR,
        );
        Self {
            preview,
            scene,
            logo,
            lang: Lang::initial(chinese, preview),
            chinese,
            options: Options::load(preview),
            status: Status::Ready,
        }
    }

    pub fn can_close(&self) -> bool {
        !matches!(self.status, Status::Installing(_))
    }

    pub fn capture(&mut self, ctx: &Context, frame: u64) -> &'static str {
        if frame == 4 {
            ctx.set_theme(Theme::Dark);
            "wakey-setup-light.png"
        } else {
            "wakey-setup-dark.png"
        }
    }

    fn header(&mut self, ui: &mut Ui, page: Rect, c: Palette) {
        let dark = ui.visuals().dark_mode;
        let x = if dark { 0.5 } else { 0. };
        let scene = area(page, 16., 16., 318., 478.);
        egui::Image::new(&self.scene)
            .uv(Rect::from_min_max(pos2(x + 0.001, 0.), pos2(x + 0.499, 1.)))
            .corner_radius(28)
            .paint_at(ui, scene);
        let drag = ui.interact(
            area(page, 0., 0., 560., 65.),
            ui.id().with("title"),
            egui::Sense::drag(),
        );
        let artwork = ui.interact(scene, ui.id().with("art"), egui::Sense::drag());
        if drag.drag_started() || artwork.drag_started() {
            ui.ctx().send_viewport_cmd(Cmd::StartDrag);
        }
        let l = self.lang;
        egui::Image::new(&self.logo).paint_at(ui, area(page, 368., 22., 30., 30.));
        let arch = if cfg!(target_arch = "aarch64") {
            "ARM64"
        } else {
            "x64"
        };
        label(
            ui,
            page.min + vec2(408., 37.),
            &format!("v{}  ·  {arch}", env!("CARGO_PKG_VERSION")),
            14.,
            c.muted,
        );
        if self.chinese
            && pill(
                ui,
                area(page, 566., 19., 70., 36.),
                l.get("简体", "繁體", "EN"),
                c.inset,
                c.ink,
            )
        {
            self.lang = match self.lang {
                Lang::Zh => Lang::Tw,
                Lang::Tw => Lang::En,
                Lang::En => Lang::Zh,
            };
        }
        if tool(
            ui,
            area(page, 644., 19., 36., 36.),
            if dark { "sun" } else { "sleep" },
            l.get("切换外观", "切換外觀", "Toggle theme"),
        ) {
            ui.ctx()
                .set_theme(if dark { Theme::Light } else { Theme::Dark });
        }
        if tool(
            ui,
            area(page, 694., 19., 36., 36.),
            "minimize",
            l.get("最小化", "最小化", "Minimize"),
        ) {
            ui.ctx().send_viewport_cmd(Cmd::Minimized(true));
        }
        if self.can_close()
            && tool(
                ui,
                area(page, 738., 19., 36., 36.),
                "close",
                l.get("关闭", "關閉", "Close"),
            )
        {
            ui.ctx().send_viewport_cmd(Cmd::Close);
        }
    }

    fn choose(&mut self, ui: &mut Ui, body: Rect, c: Palette) {
        let l = self.lang;
        let start = body.min;
        heading(
            ui,
            start + vec2(0., 98.),
            l.get("安装 Wakey", "安裝 Wakey", "Install Wakey"),
            32.,
            c.ink,
        );
        paragraph(
            ui,
            start + vec2(0., 126.),
            l.get(
                "用手机唤醒局域网设备，或远程控制这台电脑。",
                "用手機喚醒區域網路裝置，或遠端控制這部電腦。",
                "Wake devices on your network or control this PC from your phone.",
            ),
            c.muted,
        );
        heading(
            ui,
            start + vec2(0., 190.),
            l.get("安装位置", "安裝位置", "Install location"),
            15.,
            c.ink,
        );
        let field = area(body, 0., 208., 398., 50.);
        ui.painter().rect_filled(field, 17., c.surface);
        let edit = ui.put(
            area(field, 14., 6., 330., 38.),
            egui::TextEdit::singleline(&mut self.options.path)
                .frame(false)
                .font(FontId::proportional(14.))
                .desired_width(330.)
                .vertical_align(egui::Align::Center),
        );
        if edit.has_focus() {
            ui.painter().rect_stroke(
                field,
                17.,
                Stroke::new(1.5, c.primary),
                egui::StrokeKind::Inside,
            );
        }
        if edit.changed() {
            self.status = Status::Ready;
        }
        let browse = l.get("更改安装位置", "變更安裝位置", "Choose folder");
        let r = hit(ui, area(field, 350., 5., 42., 40.), browse);
        ui.painter()
            .rect_filled(r.rect, 13., if r.hovered() { c.ring } else { c.container });
        icon(ui.painter(), r.rect.center(), "folder", 21., c.primary);
        focus(ui, &r, 13.);
        let browse_clicked = r.on_hover_text(browse).clicked();
        if browse_clicked && !self.preview {
            self.browse(browse);
        }
        let (hint, color) = match self.status {
            Status::InvalidPath => (
                l.get(
                    "请填写完整的安装目录。",
                    "請填寫完整的安裝目錄。",
                    "Enter an absolute installation path.",
                )
                .to_owned(),
                c.red,
            ),
            Status::Failed(code) => (
                format!(
                    "{} ({code})",
                    l.get(
                        "安装失败，请检查目录权限或退出 Wakey 后重试",
                        "安裝失敗，請確認目錄權限或退出 Wakey 後重試",
                        "Check folder permissions or close Wakey and retry"
                    )
                ),
                c.red,
            ),
            _ => (
                l.get(
                    "配置和密钥也会保存在此，请选择私有目录。",
                    "設定與金鑰也會儲存在此，請選擇私人目錄。",
                    "Use a private folder. Settings and keys are saved here.",
                )
                .to_owned(),
                c.muted,
            ),
        };
        icon(ui.painter(), start + vec2(10., 278.), "shield", 17., color);
        label(ui, start + vec2(26., 278.), &hint, 13., color);
        let rows = area(body, 0., 305., 398., 108.);
        ui.painter().rect_filled(rows, 20., c.surface);
        ui.painter().line_segment(
            [
                rows.left_center() + vec2(53., 0.),
                rows.right_center() - vec2(18., 0.),
            ],
            Stroke::new(1., c.inset),
        );
        option(
            ui,
            area(rows, 0., 0., 398., 54.),
            "computer",
            l.get(
                "创建桌面快捷方式",
                "建立桌面捷徑",
                "Create a desktop shortcut",
            ),
            true,
            &mut self.options.desktop,
        );
        let exists = self.options.login_exists;
        let login = if exists {
            l.get(
                "保留已有的登录启动项",
                "保留既有的登入啟動項",
                "Keep existing startup entry",
            )
        } else {
            l.get(
                "登录 Windows 时打开 Wakey",
                "登入 Windows 時開啟 Wakey",
                "Open Wakey at sign-in",
            )
        };
        option(
            ui,
            area(rows, 0., 54., 398., 54.),
            "shutdown",
            login,
            !exists,
            &mut self.options.login,
        );
        if pill(
            ui,
            area(body, 117., 439., 96., 48.),
            l.get("取消", "取消", "Cancel"),
            c.base,
            c.muted,
        ) {
            ui.ctx().send_viewport_cmd(Cmd::Close);
        }
        if primary(
            ui,
            area(body, 226., 439., 172., 48.),
            l.get("开始安装", "開始安裝", "Install"),
            c,
        ) && !self.preview
        {
            self.install();
            ui.ctx().request_repaint();
        }
    }

    #[cfg(windows)]
    fn browse(&mut self, title: &str) {
        let selected = std::path::Path::new(&self.options.path);
        let mut picker = rfd::FileDialog::new().set_title(title);
        if let Some(existing) = selected.ancestors().find(|path| path.is_dir()) {
            picker = picker.set_directory(existing);
        }
        if let Some(dir) = picker.pick_folder() {
            self.options.path = dir.to_string_lossy().into_owned();
            self.status = Status::Ready;
        }
    }

    #[cfg(not(windows))]
    fn browse(&mut self, _: &str) {}

    fn install(&mut self) {
        self.options.path = self.options.path.trim().trim_matches('"').to_owned();
        if !self.options.valid_path() {
            self.status = Status::InvalidPath;
            return;
        }
        let args = self.options.args(self.lang.get("zh", "tw", "en"));
        let (tx, rx) = mpsc::channel();
        self.status = Status::Installing(rx);
        std::thread::spawn(move || {
            let _ = tx.send(invoke(&args));
        });
    }

    fn progress(&self, ui: &mut Ui, body: Rect, c: Palette) {
        let l = self.lang;
        ui.put(
            area(body, 0., 135., 46., 46.),
            egui::Spinner::new().size(42.).color(c.primary),
        );
        heading(
            ui,
            body.min + vec2(0., 225.),
            l.get("正在安装 Wakey", "正在安裝 Wakey", "Installing Wakey"),
            30.,
            c.ink,
        );
        paragraph(
            ui,
            body.min + vec2(0., 260.),
            l.get(
                "正在复制文件并创建快捷方式，请稍候。",
                "正在複製檔案並建立捷徑，請稍候。",
                "Copying files and creating shortcuts. Please wait.",
            ),
            c.muted,
        );
        ui.ctx().request_repaint_after(Duration::from_millis(50));
    }

    fn finish(&mut self, ui: &mut Ui, body: Rect, c: Palette) {
        let l = self.lang;
        let center = body.min + vec2(32., 145.);
        ui.painter().circle_filled(center, 32., c.container);
        icon(ui.painter(), center, "check", 35., c.primary);
        heading(
            ui,
            body.min + vec2(0., 223.),
            l.get("Wakey 已安装", "Wakey 已安裝", "Wakey is ready"),
            31.,
            c.ink,
        );
        paragraph(ui,body.min+vec2(0.,260.),l.get("在「设置」里选择登录时要启动的服务。首次配对时，建议先用模拟模式测试远程控制。","在「設定」裡選擇登入時要啟動的服務。首次配對時，建議先用模擬模式測試遠端控制。","Choose startup services in Settings. Try remote control in simulation mode before allowing real actions."),c.muted);
        if matches!(self.status, Status::LaunchError) {
            paragraph(
                ui,
                body.min + vec2(0., 350.),
                l.get(
                    "无法启动，请从开始菜单打开 Wakey。",
                    "無法啟動，請從開始功能表開啟 Wakey。",
                    "Open Wakey from the Start menu.",
                ),
                c.red,
            );
        }
        let close = pill(
            ui,
            area(body, 117., 439., 96., 48.),
            l.get("关闭", "關閉", "Close"),
            c.base,
            c.muted,
        );
        let launch = primary(
            ui,
            area(body, 226., 439., 172., 48.),
            l.get("打开 Wakey", "開啟 Wakey", "Open Wakey"),
            c,
        );
        if launch && !self.preview {
            let dir = PathBuf::from(&self.options.path);
            if std::process::Command::new(dir.join("Wakey.exe"))
                .current_dir(dir)
                .spawn()
                .is_err()
            {
                self.status = Status::LaunchError;
                return;
            }
        }
        if close || launch {
            ui.ctx().send_viewport_cmd(Cmd::Close);
        }
    }

    pub fn render(&mut self, ctx: &Context) {
        if let Status::Installing(rx) = &self.status {
            self.status = match rx.try_recv() {
                Ok(Ok(0)) => Status::Installed,
                Ok(Ok(n)) => Status::Failed(n),
                Ok(Err(e)) => Status::Failed(e.raw_os_error().unwrap_or(1)),
                Err(mpsc::TryRecvError::Disconnected) => Status::Failed(1),
                Err(mpsc::TryRecvError::Empty) => return self.draw(ctx),
            };
        }
        self.draw(ctx);
    }

    fn draw(&mut self, ctx: &Context) {
        if self.can_close() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(Cmd::Close);
        }
        egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ctx, |ui| {
                let c = Palette::of(ui);
                let page = ui.max_rect();
                ui.painter().rect_filled(page, 0., c.base);
                self.header(ui, page, c);
                let body = area(page, 368., 0., 398., 510.);
                match self.status {
                    Status::Installing(_) => self.progress(ui, body, c),
                    Status::Installed | Status::LaunchError => self.finish(ui, body, c),
                    _ => self.choose(ui, body, c),
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton, RawInput};
    use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};

    #[test]
    fn theme_and_language_keep_options_and_do_not_install() {
        let ctx = Context::default();
        let mut app = App::new(
            &ctx,
            PathBuf::new(),
            &crate::window::launcher_icon().unwrap(),
            true,
        );
        let out = std::env::var_os("WAKEY_RENDER_DIR").map(PathBuf::from);
        let mut renderer = EguiSoftwareRender::new(ColorFieldOrder::Bgra);
        let mut pixels = vec![[0u8; 4]; 800 * 510];
        let mut step = 0;
        let mut frame = |app: &mut App, click: Option<Pos2>, shot: Option<&str>| {
            let mut events = vec![Event::PointerGone];
            if let Some(pos) = click {
                events.push(Event::PointerMoved(pos));
                for pressed in [true, false] {
                    events.push(Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    });
                }
            }
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800., 510.))),
                time: Some(step as f64 * 0.3),
                events,
                ..Default::default()
            };
            step += 1;
            let output = ctx.run(input, |ctx| app.render(ctx));
            for shape in &output.shapes {
                if let egui::Shape::Text(t) = &shape.shape
                    && t.galley.text() != app.options.path
                {
                    assert!(
                        t.pos.x + t.galley.rect.width() <= 799.,
                        "overflow: {}",
                        t.galley.text()
                    );
                }
            }
            if let Some(dir) = &out {
                let primitives = ctx.tessellate(output.shapes, output.pixels_per_point);
                renderer.render(
                    &mut BufferMutRef::new(&mut pixels, 800, 510),
                    &primitives,
                    &output.textures_delta,
                    output.pixels_per_point,
                );
                if let Some(name) = shot {
                    let bytes: Vec<u8> = pixels
                        .iter()
                        .flat_map(|&[b, g, r, _]| [r, g, b, 255])
                        .collect();
                    image::save_buffer(
                        dir.join(format!("setup-{name}.png")),
                        &bytes,
                        800,
                        510,
                        image::ColorType::Rgba8,
                    )
                    .unwrap();
                }
            }
        };
        frame(&mut app, None, None);
        frame(&mut app, None, Some("light"));
        assert!(!ctx.style().visuals.dark_mode);
        assert!(!app.options.desktop && !app.options.login);
        frame(&mut app, Some(pos2(661., 37.)), None);
        frame(&mut app, None, Some("dark"));
        assert!(ctx.style().visuals.dark_mode);
        frame(&mut app, Some(pos2(488., 332.)), None);
        frame(&mut app, Some(pos2(723., 385.)), None);
        assert!(app.options.desktop && app.options.login);
        if app.chinese {
            frame(&mut app, Some(pos2(599., 37.)), None);
            frame(&mut app, None, Some("tw"));
            assert!(app.lang == Lang::Tw);
            frame(&mut app, Some(pos2(599., 37.)), None);
        }
        frame(&mut app, None, Some("en"));
        assert!(app.lang == Lang::En);
        assert!(app.options.desktop && app.options.login);
        frame(&mut app, Some(pos2(660., 462.)), None);
        assert!(matches!(app.status, Status::Ready));
        app.preview = false;
        let path = std::mem::take(&mut app.options.path);
        frame(&mut app, Some(pos2(660., 462.)), None);
        assert!(matches!(app.status, Status::InvalidPath));
        app.options.path = path;
        app.preview = true;
        let (tx, rx) = mpsc::channel();
        app.status = Status::Installing(rx);
        assert!(!app.can_close());
        frame(&mut app, None, Some("progress"));
        tx.send(Ok(3)).unwrap();
        frame(&mut app, None, Some("failed"));
        assert!(matches!(app.status, Status::Failed(3)));
        let (tx, rx) = mpsc::channel();
        app.status = Status::Installing(rx);
        tx.send(Ok(0)).unwrap();
        frame(&mut app, None, Some("done"));
        assert!(matches!(app.status, Status::Installed) && app.can_close());
    }

    #[test]
    fn follows_system_appearance_at_fractional_scale() {
        let ctx = Context::default();
        let mut app = App::new(
            &ctx,
            PathBuf::new(),
            &crate::window::launcher_icon().unwrap(),
            true,
        );
        ctx.set_theme(egui::ThemePreference::System);
        for (theme, scale) in [(Theme::Light, 1.25), (Theme::Dark, 1.5), (Theme::Light, 2.)] {
            let mut input = RawInput {
                system_theme: Some(theme),
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800., 510.))),
                ..Default::default()
            };
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .unwrap()
                .native_pixels_per_point = Some(scale);
            let output = ctx.run(input, |ctx| app.render(ctx));
            assert_eq!(ctx.style().visuals.dark_mode, theme == Theme::Dark);
            assert_eq!(output.pixels_per_point, scale);
            assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(t)
                if t.galley.text() == app.lang.get("开始安装","開始安裝","Install") &&
                   t.pos.x+t.galley.rect.width() < 766. && t.pos.y + t.galley.rect.height() < 490.)));
        }
    }
}
