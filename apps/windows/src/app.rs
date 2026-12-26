use crate::{
    config::{self, Computer, Device, KEY, TOKEN},
    service::{Role, Service},
    widgets::*,
};
use anyhow::Result;
use egui::{Align2, Context, FontId, Frame, Rect, Ui, UiBuilder, vec2};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use wakey_desktop_core::startup::Startup;

pub struct App {
    dir: PathBuf,
    agent: Option<Service>,
    bridge: Option<Service>,
    computer: Computer,
    devices: Vec<Device>,
    selected: usize,
    simulate: bool,
    page: Page,
    confirm: Option<Confirm>,
    message: Option<(String, Feedback)>,
    load_error: [Option<String>; 2],
    logo: egui::TextureHandle,
    lang: Language,
    has_chinese: bool,
    last_wake: Option<Instant>,
    pub preview: bool,
    pub bridge_preview: bool,
    pub settings: bool,
    login: bool,
    startup: Startup,
}

#[derive(Clone, Copy)]
enum Feedback {
    Success,
    Error,
    Info,
}

#[derive(Clone, Copy)]
enum Confirm {
    AutoLive,
    Enable,
    Remove,
}

impl App {
    pub fn new(ctx: &Context, dir: PathBuf, icon: &egui::IconData, preview: bool) -> Self {
        let has_chinese = configure(ctx);
        let original =
            image::RgbaImage::from_raw(icon.width, icon.height, icon.rgba.clone()).unwrap();
        let small =
            image::imageops::resize(&original, 88, 88, image::imageops::FilterType::Lanczos3);
        let logo = ctx.load_texture(
            "wakey",
            egui::ColorImage::from_rgba_unmultiplied([88, 88], &small),
            egui::TextureOptions::LINEAR,
        );
        let computer = if preview {
            Ok(Computer {
                id: "LEGION16".into(),
                listen: "192.168.1.20:8788".into(),
                allow: vec!["lock".into()],
            })
        } else {
            config::computer(&dir)
        };
        let devices = if preview {
            Ok(vec![Device {
                id: "LEGION16".into(),
                mac: "02:83:41:CA:0A:5A".into(),
                destination: "192.168.1.255:9".into(),
                control: "192.168.1.20:8788".into(),
            }])
        } else {
            config::devices(&dir)
        };
        let load_error = [
            computer.as_ref().err().map(|e| format!("{e:#}")),
            devices.as_ref().err().map(|e| format!("{e:#}")),
        ];
        let mut app = Self {
            login: false,
            startup: Startup::default(),
            settings: false,
            dir,
            logo,
            has_chinese,
            lang: Language(has_chinese),
            agent: None,
            bridge: None,
            simulate: true,
            selected: 0,
            page: Page::Computer,
            bridge_preview: false,
            computer: computer.unwrap_or_default(),
            devices: devices.unwrap_or_else(|_| vec![Device::new("desk".into())]),
            load_error,
            message: None,
            confirm: None,
            last_wake: None,
            preview,
        };
        if !preview {
            app.restore();
        }
        app
    }

    fn restore(&mut self) {
        let mut errors = Vec::new();
        match crate::login::enabled() {
            Ok(value) => self.login = value,
            Err(e) => errors.push(format!("Windows: {e:#}")),
        }
        match Startup::load(&self.dir) {
            Ok(prefs) => self.startup = prefs,
            Err(e) => errors.push(format!("startup.json: {e:#}")),
        }
        if self.startup.agent {
            let start = self.startup.agent_role(&self.dir).and_then(|role| {
                let simulate = matches!(role, Role::Agent(_, _, true));
                self.agent = Some(Service::start(role)?);
                self.simulate = simulate;
                Ok(())
            });
            if let Err(e) = start {
                errors.push(format!("Agent: {e:#}"));
            }
        }
        if self.startup.bridge {
            match Role::resume_bridge(&self.dir).and_then(Service::start) {
                Ok(bridge) => self.bridge = Some(bridge),
                Err(e) => errors.push(format!("Bridge: {e:#}")),
            }
        }
        if !errors.is_empty() {
            self.message = Some((errors.join(" · "), Feedback::Error));
        }
    }

    fn report(&mut self, result: Result<()>, ok: &str) {
        self.message = Some(match result {
            Ok(()) => (ok.to_owned(), Feedback::Success),
            Err(e) => (
                format!("{}  {e:#}", self.lang.get("操作失败", "Error")),
                Feedback::Error,
            ),
        });
    }

    fn save(&mut self, start: bool) -> Result<()> {
        match self.page {
            Page::Computer => {
                let (cfg, key) = config::save_computer(&self.dir, &self.computer)?;
                self.startup = Startup::load(&self.dir)?;
                if start {
                    self.agent = Some(Service::start(Role::Agent(cfg, key, self.simulate))?);
                }
            }
            Page::Bridge => {
                let cfg = config::save_devices(&self.dir, &self.devices)?;
                if start {
                    self.bridge = Some(Service::start(Role::local_bridge(cfg))?);
                }
            }
        }
        Ok(())
    }

    fn start(&mut self) {
        let result = self.save(true);
        self.report(result, self.lang.get("正在启动…", "Starting…"));
    }

    fn home_header(&mut self, ui: &mut Ui, bar: Rect) {
        let c = Palette::of(ui);
        let l = self.lang;
        let w = bar.width();
        let p = ui.painter();
        p.image(
            self.logo.id(),
            area(bar, 0., 3., 42., 42.),
            Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
            egui::Color32::WHITE,
        );
        p.text(
            bar.left_center() + vec2(52., 0.),
            Align2::LEFT_CENTER,
            "Wakey",
            FontId::proportional(26.),
            c.ink,
        );
        let tabs = [
            (Page::Computer, "computer", l.get("本机控制", "This PC")),
            (Page::Bridge, "network", l.get("唤醒桥接", "Wake bridge")),
        ];
        let tw = ((w - 400.) / 2.).clamp(122., 148.);
        let group = Rect::from_center_size(bar.center(), vec2(2. * tw + 8., 48.));
        p.rect_filled(group, 24., c.surface);
        for (idx, (page, glyph, title)) in tabs.into_iter().enumerate() {
            let r = area(group, 4. + tw * idx as f32, 4., tw, 40.);
            let resp = hit(ui, r, title);
            if resp.clicked() && self.page != page {
                self.page = page;
                self.message = None;
            }
            let active = page == self.page;
            let ink = if active { c.primary } else { c.muted };
            let p = ui.painter();
            if active || resp.hovered() {
                p.rect_filled(r, 20., if active { c.container } else { c.inset });
            }
            let galley = p.layout_no_wrap(title.to_string(), FontId::proportional(15.), ink);
            let x = r.center().x - (galley.size().x + 29.) / 2.;
            icon(p, egui::pos2(x + 10., r.center().y), glyph, 20., ink);
            p.galley(
                egui::pos2(x + 29., r.center().y - galley.size().y * 0.5),
                galley,
                ink,
            );
            focus(ui, &resp, 20.);
        }
        if tool(
            ui,
            area(bar, w - 40., 4., 40., 40.),
            "settings",
            l.get("设置", "Settings"),
        ) {
            self.settings = true;
            self.message = None;
        }
    }

    fn header(&mut self, ui: &mut Ui, bar: Rect) {
        let l = self.lang;
        let c = Palette::of(ui);
        let w = bar.width();
        if self.settings {
            label(
                ui,
                bar.left_center() + vec2(55., 0.),
                l.get("设置", "Settings"),
                23.,
                c.ink,
            );
            if tool(
                ui,
                area(bar, 0., 4., 40., 40.),
                "back",
                l.get("返回", "Back"),
            ) || (self.confirm.is_none() && ui.input(|i| i.key_pressed(egui::Key::Escape)))
            {
                self.settings = false;
                self.message = None;
            }
        } else {
            self.home_header(ui, bar);
        }
        let end = if self.settings { w } else { w - 48. };
        if tool(
            ui,
            area(bar, end - 40., 4., 40., 40.),
            "folder",
            l.get("打开配置目录", "Open config folder"),
        ) {
            let result = std::process::Command::new(
                PathBuf::from(
                    std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()),
                )
                .join("explorer.exe"),
            )
            .arg(&self.dir)
            .spawn();
            if let Err(e) = result {
                self.report(Err(e.into()), "");
            }
        }
        let dark = ui.visuals().dark_mode;
        if tool(
            ui,
            area(bar, end - 88., 4., 40., 40.),
            if dark { "sun" } else { "sleep" },
            if dark {
                l.get("浅色模式", "Light theme")
            } else {
                l.get("深色模式", "Dark theme")
            },
        ) {
            ui.ctx().set_theme(if dark {
                egui::Theme::Light
            } else {
                egui::Theme::Dark
            });
        }
        if self.has_chinese
            && pill(
                ui,
                area(bar, end - 144., 4., 48., 40.),
                l.get("EN", "中文"),
                c.surface,
                c.ink,
            )
        {
            self.lang.0 = !self.lang.0;
            self.message = None;
        }
    }

    fn service_state(&self, agent: bool) -> (&'static str, bool) {
        let l = self.lang;
        match if agent { &self.agent } else { &self.bridge } {
            None => (l.get("已停止", "Off"), false),
            Some(s) if s.endpoint.is_none() => (l.get("启动中", "Starting"), false),
            Some(_) if agent && self.simulate => (l.get("模拟中", "Test"), true),
            Some(_) => (l.get("运行中", "Running"), true),
        }
    }

    fn service_action(&mut self, running: bool, agent: bool) {
        if running {
            if agent {
                self.agent = None;
                self.simulate = true;
            } else {
                self.bridge = None;
            }
            self.message = Some((
                self.lang.get("服务已停止", "Service stopped").to_owned(),
                Feedback::Info,
            ));
        } else if agent && !self.simulate {
            self.confirm = Some(Confirm::Enable);
        } else {
            self.start();
        }
    }

    fn save_only(&mut self) {
        let result = self.save(false);
        self.report(
            result,
            self.lang
                .get("配置已保存到程序所在目录", "Saved beside Wakey.exe"),
        );
    }

    fn send_wake(&mut self) {
        let l = self.lang;
        let result = if self.last_wake.is_some_and(|t| t.elapsed().as_secs() < 3) {
            Err(anyhow::anyhow!("{}", l.get("请稍后重试", "Wait 3 seconds")))
        } else {
            self.devices[self.selected].wake()
        };
        if result.is_ok() {
            self.last_wake = Some(Instant::now());
        }
        self.report(
            result,
            l.get(
                "已发送唤醒包，尚未确认设备开机。",
                "Packet sent. Power state has not been verified.",
            ),
        );
    }

    fn overview(&mut self, ui: &mut Ui, r: Rect, agent: bool, running: bool) {
        let c = Palette::of(ui);
        let l = self.lang;
        let w = r.width();
        let title = if !agent {
            l.get("唤醒", "Wake")
        } else if running {
            l.get("停止服务", "Stop service")
        } else {
            l.get("保存并启动", "Save and start")
        };
        let scale = r.height() / 470.;
        let power_rect = Rect::from_center_size(
            r.center_top() + vec2(0., 111. * scale),
            vec2(202., 202.) * scale,
        );
        if power(ui, power_rect, title, agent && running) {
            if agent {
                self.service_action(running, true);
            } else {
                self.send_wake();
            }
        }
        let half = (w - 12.) / 2.;
        let device = area(r, 0., 236. * scale, half, 118. * scale);
        let status = area(r, half + 12., 236. * scale, half, 118. * scale);
        let id = if agent {
            &self.computer.id
        } else {
            &self.devices[self.selected].id
        };
        let (state, on) = self.service_state(agent);
        let state_color = if on { c.green } else { c.muted };
        for (tile, kind, title, ink) in [
            (
                device,
                "computer",
                if agent {
                    l.get("本机设备", "This PC")
                } else {
                    l.get("所选设备", "Selected device")
                },
                c.ink,
            ),
            (
                status,
                "signal",
                if agent {
                    l.get("服务状态", "Agent status")
                } else {
                    l.get("桥接状态", "Bridge status")
                },
                state_color,
            ),
        ] {
            surface(ui, tile);
            icon(
                ui.painter(),
                tile.min + vec2(29., 28. * scale),
                kind,
                25.,
                ink,
            );
            label(ui, tile.min + vec2(16., 64. * scale), title, 13., c.muted);
        }
        line(
            ui,
            area(device, 16., 76. * scale, half - 30., 28. * scale),
            if id.is_empty() { "—" } else { id },
            21.,
            c.ink,
        );
        let size = ui
            .painter()
            .layout_no_wrap(state.into(), FontId::proportional(13.), state_color)
            .size();
        let badge = area(status, 16., 78. * scale, size.x + 22., 26. * scale);
        ui.painter().rect_filled(
            badge,
            13.,
            if on {
                c.surface.lerp_to_gamma(c.green, 0.14)
            } else {
                c.inset
            },
        );
        ui.painter().text(
            badge.center(),
            Align2::CENTER_CENTER,
            state,
            FontId::proportional(13.),
            state_color,
        );
        let key = area(r, 0., 370. * scale, w, 100. * scale);
        surface(ui, key);
        let (name, file) = if agent {
            (l.get("控制密钥", "Control key"), KEY)
        } else {
            (l.get("桥接令牌", "Bridge token"), TOKEN)
        };
        let exists = !self.preview && self.dir.join(file).is_file();
        let detail = if exists {
            "••••  ••••  ••••  ••••"
        } else {
            l.get("首次保存时自动生成", "Generated on first save")
        };
        icon(
            ui.painter(),
            key.min + vec2(31., 34. * scale),
            "key",
            23.,
            c.primary,
        );
        label(ui, key.min + vec2(51., 34. * scale), name, 17., c.ink);
        label(ui, key.min + vec2(20., 67. * scale), detail, 13., c.muted);
        let mut copy = ui.new_child(UiBuilder::new().max_rect(key));
        if !exists {
            copy.disable();
        }
        if tool(
            &mut copy,
            area(key, w - 60., 50. * scale - 20., 40., 40.),
            "copy",
            l.get("复制", "Copy"),
        ) {
            let result = config::secret(&self.dir, file).map(|s| ui.ctx().copy_text(s));
            self.report(
                result,
                l.get(
                    "已复制。请仅在可信设备上粘贴，用后清理剪贴板。",
                    "Copied. Paste only on a trusted device and clear the clipboard.",
                ),
            );
        }
    }

    fn network_card(&mut self, ui: &mut Ui, r: Rect, running: bool, height: f32) -> Rect {
        let l = self.lang;
        let c = Palette::of(ui);
        let w = r.width();
        let scale = r.height() / 470.;
        let settings = area(r, 0., 0., w, height * scale);
        surface(ui, settings);
        icon(
            ui.painter(),
            r.min + vec2(34., 36. * scale),
            "network",
            24.,
            c.primary,
        );
        label(
            ui,
            r.min + vec2(58., 36. * scale),
            l.get("网络信息", "Network details"),
            19.,
            c.ink,
        );
        if !running
            && pill(
                ui,
                area(r, w - 118., 36. * scale - 18.5, 96., 37.),
                l.get("仅保存", "Save only"),
                c.container,
                c.primary,
            )
        {
            self.save_only();
        }
        settings
    }

    fn agent_form(&mut self, ui: &mut Ui, r: Rect, running: bool) {
        let l = self.lang;
        let c = Palette::of(ui);
        let w = r.width();
        let scale = r.height() / 470.;
        self.network_card(ui, r, running, 170.);
        let mut form = ui.new_child(UiBuilder::new().id_salt("agent").max_rect(r));
        if running {
            form.disable();
        }
        let data = &mut self.computer;
        let half = (w - 60.) / 2.;
        field(
            &mut form,
            area(r, 22., 76. * scale, half, 70.),
            l.get("设备 ID", "Device ID"),
            &mut data.id,
            "desk",
        );
        field(
            &mut form,
            area(r, 38. + half, 76. * scale, half, 70.),
            l.get("本机 IP 和端口", "Local IP and port"),
            &mut data.listen,
            "192.168.1.20:8788",
        );

        label(
            ui,
            r.min + vec2(3., 208. * scale),
            l.get("允许手机对本机执行", "Allow on this PC"),
            18.,
            c.ink,
        );
        ui.painter().text(
            r.right_top() + vec2(-5., 208. * scale),
            Align2::RIGHT_CENTER,
            format!("{} / 4", data.allow.len()),
            FontId::proportional(14.),
            c.muted,
        );
        let stride = (w + 12.) / 4.;
        for (index, (id, title)) in [
            ("shutdown", l.get("关机", "Shut down")),
            ("restart", l.get("重启", "Restart")),
            ("sleep", l.get("睡眠", "Sleep")),
            ("lock", l.get("锁屏", "Lock")),
        ]
        .into_iter()
        .enumerate()
        {
            let enabled = data.allow.iter().any(|a| a == id);
            let tile = area(
                r,
                index as f32 * stride,
                235. * scale,
                stride - 12.,
                107. * scale,
            );
            if action(&mut form, tile, id, title, enabled) {
                if enabled {
                    data.allow.retain(|v| v != id);
                } else {
                    data.allow.push(id.to_owned());
                }
            }
        }
        let mode = area(r, 0., 370. * scale, w, 100. * scale);
        surface(ui, mode);
        let danger = if self.simulate { c.primary } else { c.red };
        icon(
            ui.painter(),
            mode.min + vec2(34., 34. * scale),
            "shield",
            24.,
            danger,
        );
        label(
            ui,
            mode.min + vec2(57., 34. * scale),
            l.get("模拟模式", "Test mode"),
            17.,
            c.ink,
        );
        let detail = if self.simulate {
            l.get(
                "只验证配对和请求，不会执行电源操作。",
                "Check pairing and requests without executing actions.",
            )
        } else {
            l.get(
                "配对的手机可以执行已选操作。",
                "Paired phones can perform the selected actions.",
            )
        };
        line(
            ui,
            area(mode, 22., 67. * scale - 14., w - 120., 28.),
            detail,
            14.,
            if self.simulate { c.muted } else { c.red },
        );
        toggle(
            &mut form,
            area(mode, w - 77., 50. * scale - 16., 55., 32.),
            l.get("模拟模式", "Test mode"),
            &mut self.simulate,
        );
    }

    fn bridge_form(&mut self, ui: &mut Ui, r: Rect, running: bool) {
        let l = self.lang;
        let c = Palette::of(ui);
        let w = r.width();
        let scale = r.height() / 470.;
        let card = self.network_card(ui, r, running, 350.);
        let has_more = self.devices.len() > 1;
        let right = if running {
            22.
        } else if has_more {
            122.
        } else {
            72.
        };
        let chooser = area(r, 22., 70. * scale, w - right - 22., 40.);
        let mut targets = ui.new_child(UiBuilder::new().max_rect(chooser));
        egui::ComboBox::from_id_salt("target")
            .width(chooser.width())
            .truncate()
            .selected_text(text(&self.devices[self.selected].id, 16., c.ink))
            .show_ui(&mut targets, |ui| {
                for (i, d) in self.devices.iter().enumerate() {
                    ui.selectable_value(&mut self.selected, i, &d.id);
                }
            });
        if !running {
            if tool(
                ui,
                area(r, w - right + 10., 70. * scale - 2., 40., 40.),
                "add",
                l.get("添加设备", "Add device"),
            ) {
                let mut n = self.devices.len() + 1;
                while self.devices.iter().any(|d| d.id == format!("desk{n}")) {
                    n += 1;
                }
                self.selected = self.devices.len();
                self.devices.push(Device::new(format!("desk{n}")));
            }
            if has_more
                && tool(
                    ui,
                    area(r, w - 62., 70. * scale - 2., 40., 40.),
                    "trash",
                    l.get("移除", "Remove"),
                )
            {
                self.confirm = Some(Confirm::Remove);
            }
        }
        let half = (w - 60.) / 2.;
        let mut form = ui.new_child(
            UiBuilder::new()
                .id_salt(("bridge", self.selected))
                .max_rect(card),
        );
        if running {
            form.disable();
        }
        let d = &mut self.devices[self.selected];
        field(
            &mut form,
            area(card, 22., 135. * scale, half, 70.),
            l.get("设备 ID", "Device ID"),
            &mut d.id,
            "desk",
        );
        field(
            &mut form,
            area(card, half + 38., 135. * scale, half, 70.),
            l.get("目标 MAC 地址", "Target MAC"),
            &mut d.mac,
            "02:AB:CD:EF:01:23",
        );
        field(
            &mut form,
            area(card, 22., 234. * scale, half, 70.),
            l.get("广播地址和端口", "Broadcast and port"),
            &mut d.destination,
            "192.168.1.255:9",
        );
        field(
            &mut form,
            area(card, half + 38., 234. * scale, half, 70.),
            l.get("控制地址（可选）", "Agent (optional)"),
            &mut d.control,
            "192.168.1.20:8788",
        );
        let service = area(r, 0., 370. * scale, w, 100. * scale);
        surface(ui, service);
        label(
            ui,
            service.min + vec2(22., 32. * scale),
            "127.0.0.1:8787",
            17.,
            c.ink,
        );
        line(
            ui,
            area(service, 22., 64. * scale - 13., w - 198., 26.),
            l.get(
                "手机使用你提供的 HTTPS 地址。",
                "Use your HTTPS address on the phone.",
            ),
            14.,
            c.muted,
        );
        let (title, fill) = if running {
            (l.get("停止服务", "Stop service"), c.red)
        } else {
            (l.get("保存并启动", "Save and start"), c.primary)
        };
        if pill(
            ui,
            area(service, w - 163., 50. * scale - 23., 141., 46.),
            title,
            fill,
            c.on_primary,
        ) {
            self.service_action(running, false);
        }
    }

    fn guide(&mut self, ui: &mut Ui) {
        let l = self.lang;
        let c = Palette::of(ui);
        let width = (ui.available_width() - 18.) / 2.;
        ui.spacing_mut().item_spacing.x = 18.;
        ui.columns(2, |columns| {
            c.card().show(&mut columns[0], |ui| {
                ui.set_width(width - 48.);
                ui.set_min_height(330.);
                ui.label(text(l.get("启动设置", "Startup"), 21., c.ink).strong());
                ui.add_space(6.);
                let agent = self.startup.agent;
                let bridge = self.startup.bridge;
                let live = self.startup.live();
                for (index, title, state, ready) in [
                    (0, l.get("登录 Windows 时打开 Wakey", "Open Wakey at sign-in"), self.login, true),
                    (1, l.get("启动本机控制", "Start Wakey Agent"), agent, agent || self.preview || self.dir.join(KEY).is_file()),
                    (2, l.get("自启时允许真实操作", "Allow real actions on startup"), live, agent),
                    (3, l.get("启动唤醒桥接", "Start wake bridge"), bridge, bridge || self.preview || self.dir.join(TOKEN).is_file()),
                ] {
                    let (r, _) = ui.allocate_exact_size(vec2(width - 48., 48.), egui::Sense::hover());
                    let mut row = ui.new_child(UiBuilder::new().max_rect(r).id_salt(index));
                    if !ready { row.disable(); }
                    let ink = if !ready { c.muted } else if index == 2 && live { c.red } else { c.ink };
                    line(&mut row, area(r,0.,0.,r.width()-60.,48.),title,15.,ink);
                    let mut next = state;
                    toggle(&mut row,area(r,r.width()-55.,8.,55.,32.),title,&mut next);
                    if state == next || self.preview { continue; }
                    let result = match index {
                        0 => crate::login::set(next).map(|()| self.login = next),
                        1 => self.startup.update(&self.dir, next, bridge, false, None),
                        2 if next => { self.confirm = Some(Confirm::AutoLive); continue; }
                        2 => self.startup.update(&self.dir, agent, bridge, false, None),
                        _ => self.startup.update(&self.dir, agent, next, live, None),
                    };
                    self.report(result, l.get("启动设置已保存", "Startup settings saved"));
                }
                ui.separator();
                ui.label(text(l.get("先保存对应配置。服务开关在下次打开 Wakey 时生效。默认只模拟操作，修改配置或密钥后需要重新授权。",
                    "Save each service first. Changes apply next launch. Agent simulates by default. Changing its settings or key requires new approval."),14.,c.muted));
            });
            c.card().show(&mut columns[1],|ui| {
                ui.set_width(width - 48.);
                ui.set_min_height(330.);
                for (title,body) in [
                    (l.get("本机控制 · Wakey Agent","This PC · Wakey Agent"),
                     l.get("允许配对手机锁屏、睡眠、重启或关闭本机。先勾选权限并以模拟模式启动。将本机地址和设备 ID 填到桥接端，把控制密钥复制到手机。","Let a paired phone lock, suspend, restart or shut down this PC. Test pairing in simulation. Add this PC’s address and ID to the bridge and copy the control key to your phone.")),
                    (l.get("唤醒桥接","Wake bridge"),
                     l.get("在常开电脑上运行。手机填写你的 HTTPS 地址、设备 ID 和桥接令牌。已有 NAS 桥接时可跳过。","Run on an always-on PC. Use your HTTPS URL, device ID and bridge token on Android. Skip if using a NAS bridge.")),
                    (l.get("只需唤醒这台电脑","Wake this PC"),
                     l.get("开启主板和网卡的网络唤醒功能。同一局域网内，手机可直接向目标 MAC 发包。","Enable Wake-on-LAN in the firmware and network adapter. On the same LAN the phone can wake this PC directly.")),
                ] {
                    ui.label(text(title,17.,c.primary).strong());
                    ui.label(text(body,14.,c.muted));
                    ui.add_space(6.);
                }
            });
        });
    }

    fn dashboard(&mut self, ui: &mut Ui, r: Rect) {
        let c = Palette::of(ui);
        let l = self.lang;
        let agent = self.page == Page::Computer;
        if let Some(error) = &self.load_error[usize::from(!agent)] {
            ui.colored_label(c.red,l.get("无法读取已有配置。请修复文件后重启，原文件已保留。","Cannot read the existing file. Repair it and restart. Nothing was overwritten."));
            ui.label(error);
            return;
        }
        let gap = if r.width() < 820. { 16. } else { 24. };
        let w = (r.width() * 0.354).round();
        let left = area(r, 0., 0., w, r.height());
        let right = area(r, w + gap, 0., r.width() - w - gap, r.height());
        let running = if agent {
            self.agent.is_some()
        } else {
            self.bridge.is_some()
        };
        if agent {
            self.agent_form(ui, right, running);
        } else {
            self.bridge_form(ui, right, running);
        }
        self.overview(ui, left, agent, running);
    }

    fn footer(&self, ui: &mut Ui) {
        let c = Palette::of(ui);
        ui.horizontal_wrapped(|ui| {
            for (name, agent) in [("Agent", true), ("Bridge", false)] {
                let (s, on) = self.service_state(agent);
                let ink = if on { c.green } else { c.muted };
                let (dot, _) = ui.allocate_exact_size(vec2(8., 20.), egui::Sense::hover());
                ui.painter().circle_filled(dot.center(), 3.8, ink);
                ui.label(text(format!("{name} · {s}"), 13., ink));
                ui.add_space(10.);
            }
            ui.label(text(
                self.lang.get(
                    "最小化可保持运行，关闭窗口会停止两项服务。",
                    "Minimize to keep running. Closing the window stops both services.",
                ),
                13.,
                c.muted,
            ));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(text(
                    format!("v{}", env!("CARGO_PKG_VERSION")),
                    13.,
                    c.muted,
                ));
            });
        });
    }

    fn dialog(&mut self, ctx: &Context, action: Confirm) {
        let l = self.lang;
        let c = Palette::new(ctx.theme() == egui::Theme::Dark);
        let r = egui::Modal::new("confirm".into())
            .frame(c.card())
            .show(ctx, |ui| {
                ui.set_width(365.);
                let (title, body) = match action {
                    Confirm::AutoLive => (
                        l.get("允许每次启动后远程控制？", "Allow remote actions on every launch?"),
                        format!("{}  ·  {}\n{}",self.computer.id,self.computer.allow.join(", "),
                            l.get("知道控制密钥的配对设备将能在登录后执行以上操作，关机可能导致数据丢失。", "Paired devices with the key can perform these actions after sign-in. Shutdown may discard unsaved work.")),
                    ),
                    Confirm::Enable => (
                        l.get("允许真实电源操作？", "Enable real power actions?"),
                        format!(
                            "{}  ·  {}\n{}",
                            self.computer.id,
                            self.computer.allow.join(", "),
                            l.get(
                                "已配对的手机将能执行以上操作，请先保存工作。",
                                "A paired phone can execute these actions. Save your work first."
                            )
                        ),
                    ),
                    Confirm::Remove => (
                        l.get("从列表中移除设备？", "Remove this device?"),
                        self.devices[self.selected].id.clone(),
                    ),
                };
                ui.label(text(title, 20., c.ink).strong());
                ui.label(body);
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::new(l.get("取消", "Cancel")).corner_radius(18))
                        .clicked()
                    {
                        self.confirm = None;
                    }
                    if ui
                        .add(
                            egui::Button::new(text(l.get("确认", "Confirm"), 15., c.base))
                                .fill(c.red)
                                .corner_radius(18),
                        )
                        .clicked()
                    {
                        self.confirm = None;
                        match action {
                            Confirm::AutoLive => {
                                let result = self.startup.update(&self.dir, true, self.startup.bridge, true, Some(&self.computer));
                                self.report(result, l.get("下次启动时允许真实操作", "Real actions enabled for next launch"));
                            }
                            Confirm::Enable => self.start(),
                            Confirm::Remove => {
                                self.devices.remove(self.selected);
                                self.selected = self.selected.min(self.devices.len() - 1);
                                self.message = Some((
                                    l.get("请保存以应用更改", "Save to apply changes").into(),
                                    Feedback::Info,
                                ));
                            }
                        }
                    }
                });
            });
        if r.should_close() {
            self.confirm = None;
        }
    }

    pub fn render(&mut self, ctx: &Context) {
        if self.bridge_preview {
            self.page = Page::Bridge;
        }
        for (name, slot) in [("Agent", &mut self.agent), ("Bridge", &mut self.bridge)] {
            if let Some(service) = slot {
                ctx.request_repaint_after(Duration::from_millis(250));
                let was_starting = service.endpoint.is_none();
                if let Err(err) = service.poll() {
                    self.message = Some((format!("{name}  {err:#}"), Feedback::Error));
                    *slot = None;
                    if name == "Agent" {
                        self.simulate = true;
                    }
                } else if was_starting
                    && service.endpoint.is_some()
                    && !matches!(self.message, Some((_, Feedback::Error)))
                {
                    self.message = Some((
                        format!("{name}  {}", self.lang.get("已启动", "started")),
                        Feedback::Success,
                    ));
                }
            }
        }
        let c = Palette::new(ctx.theme() == egui::Theme::Dark);
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(c.base)
                    .inner_margin(egui::Margin::symmetric(24, 18)),
            )
            .show(ctx, |ui| {
                let width = ui.available_width().min(1040.);
                let x = ui.available_rect_before_wrap().center().x - width / 2.;
                let top = ui.available_rect_before_wrap().top();
                let header = Rect::from_min_size(egui::pos2(x, top), vec2(width, 48.));
                self.header(ui, header);
                let footer = Rect::from_min_size(
                    egui::pos2(x, ui.max_rect().bottom() - 27.),
                    vec2(width, 27.),
                );
                let compact = ui.max_rect().height() < 580.;
                let body = Rect::from_min_max(
                    header.left_bottom() + vec2(0., if compact { 16. } else { 23. }),
                    footer.right_top() - vec2(0., if compact { 12. } else { 18. }),
                );
                let mut body_ui = ui.new_child(UiBuilder::new().id_salt("content").max_rect(body));
                egui::ScrollArea::vertical()
                    .id_salt((self.page as u8, self.settings))
                    .auto_shrink([false, false])
                    .show(&mut body_ui, |ui| {
                        if self.settings {
                            self.guide(ui);
                        } else {
                            let (r, _) = ui.allocate_exact_size(
                                vec2(ui.available_width(), body.height().clamp(378., 470.)),
                                egui::Sense::hover(),
                            );
                            let mut dashboard =
                                ui.new_child(UiBuilder::new().id_salt(self.page as u8).max_rect(r));
                            self.dashboard(&mut dashboard, r);
                        }
                    });
                let mut status = ui.new_child(UiBuilder::new().max_rect(footer));
                if let Some((msg, kind)) = &self.message {
                    let ink = match kind {
                        Feedback::Success => c.green,
                        Feedback::Error => c.red,
                        Feedback::Info => c.muted,
                    };
                    let close = area(footer, width - 66., -4., 66., 34.);
                    status
                        .place(
                            area(footer, 0., 0., width - 78., 27.),
                            egui::Label::new(text(msg, 14., ink))
                                .halign(egui::Align::Min)
                                .truncate(),
                        )
                        .on_hover_text(msg);
                    if pill(
                        &mut status,
                        close,
                        self.lang.get("关闭", "Close"),
                        c.surface,
                        c.ink,
                    ) {
                        self.message = None;
                    }
                } else {
                    self.footer(&mut status);
                }
            });
        if let Some(action) = self.confirm {
            self.dialog(ctx, action);
        }
    }
}

#[cfg(test)]
mod interactions {
    use super::*;
    use egui::{Event, PointerButton, Pos2, RawInput, pos2};

    // Drive the actual controls with pointer events. Never accept a power action.
    fn click(ctx: &Context, app: &mut App, pos: Pos2) {
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        for events in [
            vec![Event::PointerMoved(pos)],
            vec![button(true)],
            vec![button(false)],
        ] {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(984., 628.))),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| app.render(ctx));
        }
    }

    fn dashboard() -> (Context, App) {
        let ctx = Context::default();
        let icon = crate::window::launcher_icon().unwrap();
        let app = App::new(
            &ctx,
            std::env::temp_dir().join("wakey-preview-only"),
            &icon,
            true,
        );
        (ctx, app)
    }

    #[test]
    fn actions_configure_permissions_and_real_mode_requires_confirmation() {
        let (ctx, mut app) = dashboard();
        let shutdown = pos2(445., 371.);
        click(&ctx, &mut app, shutdown);
        assert_eq!(app.computer.allow, ["lock", "shutdown"]);
        click(&ctx, &mut app, shutdown);
        assert_eq!(app.computer.allow, ["lock"]);
        assert!(app.simulate);
        click(&ctx, &mut app, pos2(910., 508.));
        assert!(!app.simulate);
        click(&ctx, &mut app, pos2(95., 103.));
        assert!(app.confirm.is_none());
        click(&ctx, &mut app, pos2(190., 199.));
        assert!(matches!(app.confirm, Some(Confirm::Enable)));
        assert!(app.agent.is_none());
    }

    #[test]
    fn settings_is_a_child_of_the_selected_page() {
        let (ctx, mut app) = dashboard();
        assert!(!app.settings);
        click(&ctx, &mut app, pos2(566., 42.));
        app.devices[0].id = "unsaved".into();
        click(&ctx, &mut app, pos2(940., 42.));
        assert!(app.settings);
        click(&ctx, &mut app, pos2(44., 42.));
        assert!(!app.settings && app.page == Page::Bridge);
        assert_eq!(app.devices[0].id, "unsaved");
    }

    #[test]
    fn bridge_adds_and_confirms_removal_without_starting() {
        let (ctx, mut app) = dashboard();
        click(&ctx, &mut app, pos2(566., 42.));
        assert!(app.page == Page::Bridge);
        click(&ctx, &mut app, pos2(918., 177.));
        assert_eq!((app.selected, app.devices.len()), (1, 2));
        click(&ctx, &mut app, pos2(918., 177.));
        assert!(matches!(app.confirm, Some(Confirm::Remove)));
        assert_eq!(app.devices.len(), 2);
        assert!(app.bridge.is_none());
    }
}
