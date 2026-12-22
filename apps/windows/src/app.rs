use crate::{
    config::{self, Computer, Device, KEY, TOKEN},
    service::{Role, Service},
    widgets::*,
};
use anyhow::Result;
use eframe::egui::{self, Color32 as Color, Context, Frame, Layout, Ui, vec2};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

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
    message: Option<(String, Color)>,
    load_error: [Option<String>; 2],
    logo: egui::TextureHandle,
    lang: Language,
    has_chinese: bool,
    last_wake: Option<Instant>,
    pub preview: bool,
    pub bridge_preview: bool,
    pub capture_at: Option<u64>,
}

#[derive(Clone, Copy)]
enum Confirm {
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
                id: "desk".into(),
                listen: "192.168.1.20:8788".into(),
                allow: vec!["lock".into()],
            })
        } else {
            config::computer(&dir)
        };
        let devices = if preview {
            Ok(vec![Device {
                id: "desk".into(),
                mac: "02:AB:CD:EF:01:23".into(),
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
        Self {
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
            capture_at: preview.then_some(4),
            computer: computer.unwrap_or_default(),
            devices: devices.unwrap_or_else(|_| vec![Device::new("desk".into())]),
            load_error,
            message: None,
            confirm: None,
            last_wake: None,
            preview,
        }
    }

    fn report(&mut self, result: Result<()>, ok: &str) {
        self.message = Some(match result {
            Ok(()) => (ok.to_owned(), GREEN),
            Err(e) => (
                format!("{}  {e:#}", self.lang.get("操作失败", "Error")),
                RED,
            ),
        });
    }

    fn save(&mut self, start: bool) -> Result<()> {
        match self.page {
            Page::Computer => {
                let (cfg, key) = config::save_computer(&self.dir, &self.computer)?;
                if start {
                    self.agent = Some(Service::start(Role::Agent(cfg, key, self.simulate))?);
                }
            }
            Page::Bridge => {
                let cfg = config::save_devices(&self.dir, &self.devices)?;
                if start {
                    self.bridge = Some(Service::start(Role::Bridge(
                        cfg,
                        ([127, 0, 0, 1], 8787).into(),
                    ))?);
                }
            }
            Page::Guide => {}
        }
        Ok(())
    }

    fn start(&mut self) {
        let result = self.save(true);
        self.report(result, self.lang.get("正在启动…", "Starting…"));
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        ui.set_width(184.);
        ui.horizontal(|ui| {
            ui.image((self.logo.id(), vec2(44., 44.)));
            ui.label(text("Wakey", 26., INK).strong());
        });
        ui.add_space(26.);
        let previous = self.page;
        nav(
            ui,
            lang.get("本机控制", "This PC"),
            Page::Computer,
            &mut self.page,
        );
        nav(
            ui,
            lang.get("唤醒桥接", "Wake bridge"),
            Page::Bridge,
            &mut self.page,
        );
        nav(
            ui,
            lang.get("连接指南", "Connection guide"),
            Page::Guide,
            &mut self.page,
        );
        if self.page != previous {
            self.message = None;
        }
        ui.with_layout(Layout::bottom_up(egui::Align::Min), |ui| {
            ui.horizontal(|ui| {
                ui.label(text(format!("v{}", env!("CARGO_PKG_VERSION")), 13., SUBTLE));
                if self.has_chinese && ui.link(lang.get("English", "简体中文")).clicked() {
                    self.lang.0 = !self.lang.0;
                }
            });
            if ui
                .link(lang.get("打开配置目录", "Open config folder"))
                .clicked()
            {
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
            ui.add_space(16.);
            ui.separator();
            for (name, service) in [("Bridge", &self.bridge), ("Agent", &self.agent)] {
                let on = service.as_ref().is_some_and(|s| s.endpoint.is_some());
                let label = match (service, on) {
                    (None, _) => lang.get("已停止", "Off"),
                    (_, false) => lang.get("启动中", "Starting"),
                    _ if name == "Agent" && self.simulate => lang.get("模拟中", "Test"),
                    _ => lang.get("运行中", "On"),
                };
                ui.horizontal(|ui| {
                    ui.label(text(name, 14., SUBTLE));
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        status(ui, label, on)
                    });
                });
            }
        });
    }

    fn agent_form(&mut self, ui: &mut Ui) {
        let l = self.lang;
        let data = &mut self.computer;
        ui.columns(2, |col| {
            field(
                &mut col[0],
                l.get("设备 ID", "Device ID"),
                &mut data.id,
                "desk",
            );
            field(
                &mut col[1],
                l.get("本机局域网 IP 和端口", "Local IP and port"),
                &mut data.listen,
                "192.168.1.20:8788",
            );
        });
        ui.add_space(8.);
        ui.label(text(
            l.get("允许手机执行的操作", "Allowed actions"),
            14.,
            SUBTLE,
        ));
        ui.columns(4, |columns| {
            for (ui, (id, label)) in columns.iter_mut().zip([
                ("lock", l.get("锁屏", "Lock")),
                ("sleep", l.get("睡眠", "Sleep")),
                ("restart", l.get("重启", "Restart")),
                ("shutdown", l.get("关机", "Shut down")),
            ]) {
                let on = data.allow.iter().any(|a| a == id);
                if action(ui, id, label, on) {
                    if on {
                        data.allow.retain(|v| v != id);
                    } else {
                        data.allow.push(id.into());
                    }
                }
            }
        });
        ui.add_space(6.);
        ui.separator();
        ui.checkbox(&mut self.simulate, l.get("模拟模式", "Test mode"));
        ui.label(text(
            if self.simulate {
                l.get(
                    "只验证配对和请求，不会执行实际操作。",
                    "Verify pairing and requests without performing any power actions.",
                )
            } else {
                l.get(
                    "已配对的设备将能执行上面选中的操作。",
                    "Paired phones will be able to perform the selected actions.",
                )
            },
            14.,
            if self.simulate { SUBTLE } else { RED },
        ));
    }

    fn bridge_form(&mut self, ui: &mut Ui) {
        let l = self.lang;
        ui.horizontal(|ui| {
            let name = self.devices[self.selected].id.clone();
            egui::ComboBox::from_id_salt("target")
                .width(200.)
                .selected_text(name)
                .truncate()
                .show_ui(ui, |ui| {
                    for (i, device) in self.devices.iter().enumerate() {
                        ui.selectable_value(&mut self.selected, i, &device.id);
                    }
                });
            if self.bridge.is_some() {
                return;
            }
            if button(ui, l.get("+ 添加设备", "+ Add"), TINT, BLUE) {
                let mut n = self.devices.len() + 1;
                while self.devices.iter().any(|d| d.id == format!("desk{n}")) {
                    n += 1;
                }
                self.selected = self.devices.len();
                self.devices.push(Device::new(format!("desk{n}")));
            }
            if self.devices.len() > 1 && button(ui, l.get("移除", "Remove"), CLOUD, RED) {
                self.confirm = Some(Confirm::Remove);
            }
        });
        ui.add_space(4.);
        let d = &mut self.devices[self.selected];
        ui.push_id(self.selected, |ui| {
            if self.bridge.is_some() {
                ui.disable();
            }
            ui.columns(2, |col| {
                field(
                    &mut col[0],
                    l.get("设备 ID", "Device ID"),
                    &mut d.id,
                    "desk",
                );
                field(
                    &mut col[1],
                    l.get("目标网卡 MAC", "Target MAC"),
                    &mut d.mac,
                    "02:AB:CD:EF:01:23",
                );
            });
            ui.columns(2, |col| {
                field(
                    &mut col[0],
                    l.get("广播地址和端口", "Broadcast and port"),
                    &mut d.destination,
                    "192.168.1.255:9",
                );
                field(
                    &mut col[1],
                    l.get("控制地址（可选）", "Agent endpoint (optional)"),
                    &mut d.control,
                    "192.168.1.20:8788",
                );
            });
        });
        ui.label(text(
            l.get(
                "端口 8787 仅在本机监听，手机通过 HTTPS 反向代理连接。",
                "Port 8787 is local only. Connect your phone via an HTTPS reverse proxy.",
            ),
            14.,
            SUBTLE,
        ));
    }

    fn guide(&self, ui: &mut Ui) {
        let l = self.lang;
        for (n,title,body) in [
            ("01", l.get("只需唤醒这台电脑","Wake this PC"),
             l.get("在主板和有线网卡上开启网络唤醒。手机与电脑在同一局域网时，直接向目标 MAC 发包即可，不用启动服务。","Enable Wake-on-LAN in the firmware and network adapter. On the same LAN the phone can send a packet directly, without a service.")),
            ("02",l.get("让手机控制本机","Control this PC"),
             l.get("填写本机地址，先启动模拟模式。将设备 ID 和控制地址填到常开桥接中，再将控制密钥交给手机。防火墙只允许桥接主机访问 TCP 8788。","Start in test mode. Enter this device ID and endpoint on your bridge. Copy the control key to the phone. Restrict TCP 8788 to your bridge.")),
            ("03",l.get("从外网唤醒其他设备","Wake devices remotely"),
             l.get("在常开电脑启动桥接，配置 HTTPS 反向代理指向 http://127.0.0.1:8787。手机填写 HTTPS 域名、设备 ID 和桥接令牌。已有 NAS 桥接时可以跳过。","Run the bridge on an always-on PC. Proxy HTTPS to http://127.0.0.1:8787. Give the phone your HTTPS domain, device ID and bridge token. Skip if using a NAS bridge."))
        ] {
            card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(text(format!("{n}    {title}"),17.,BLUE).strong());
                ui.label(text(body,15.,SUBTLE));
            });
        }
    }

    fn content(&mut self, ui: &mut Ui) {
        let l = self.lang;
        let agent = self.page == Page::Computer;
        let (title, desc) = match self.page {
            Page::Computer => (
                l.get("本机控制", "This PC"),
                l.get(
                    "通过已配对的桥接，接收手机的电源操作请求。",
                    "Receive power requests from your phone through a paired bridge.",
                ),
            ),
            Page::Bridge => (
                l.get("唤醒桥接", "Wake bridge"),
                l.get(
                    "在这台常开电脑上，向局域网设备转发唤醒和控制请求。",
                    "Use this always-on PC to wake and control other devices on your network.",
                ),
            ),
            Page::Guide => (
                l.get("连接指南", "Connection guide"),
                l.get(
                    "两项服务可以独立使用，也能同时运行。",
                    "Use either service independently or run both together.",
                ),
            ),
        };
        ui.label(text(title, 28., INK).strong());
        ui.label(text(desc, 15., SUBTLE));
        ui.add_space(10.);
        if self.page == Page::Guide {
            return self.guide(ui);
        }
        if let Some(error) = &self.load_error[usize::from(!agent)] {
            ui.colored_label(RED, l.get("无法读取已有配置。请修复文件后重启，原文件已保留。","Cannot read the existing file. Repair it and restart. Nothing was overwritten."));
            ui.label(error);
            return;
        }
        let active = if agent { &self.agent } else { &self.bridge };
        let running = active.is_some();
        let endpoint = active.as_ref().and_then(|s| s.endpoint);
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            if agent {
                ui.add_enabled_ui(!running, |ui| self.agent_form(ui));
            } else {
                self.bridge_form(ui);
            }
        });
        ui.add_space(4.);
        let (label, file) = if agent {
            (l.get("控制密钥", "Control key"), KEY)
        } else {
            (l.get("桥接令牌", "Bridge token"), TOKEN)
        };
        let exists = !self.preview && self.dir.join(file).is_file();
        card().show(ui,|ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(text(label,16.,INK).strong());
                    ui.label(text(if exists { "••••   ••••   ••••   ••••" }
                        else {l.get("首次保存时自动生成","Generated on first save")},14.,SUBTLE));
                });
                ui.with_layout(Layout::right_to_left(egui::Align::Center),|ui| {
                    ui.add_enabled_ui(exists,|ui| {
                        if button(ui,l.get("复制","Copy"),TINT,BLUE) {
                            let result = config::secret(&self.dir,file).map(|s| ui.ctx().copy_text(s));
                            self.report(result,l.get("已复制。仅在可信设备上粘贴，用后清理剪贴板。","Copied. Paste only on a trusted device and clear the clipboard."));
                        }
                    });
                });
            });
        });
        ui.add_space(6.);
        ui.horizontal_wrapped(|ui| {
            if running {
                if button(ui, l.get("停止服务", "Stop service"), RED, Color::WHITE) {
                    if agent {
                        self.agent = None;
                        self.simulate = true;
                    } else {
                        self.bridge = None;
                    }
                    self.message =
                        Some((l.get("服务已停止", "Service stopped").to_owned(), SUBTLE));
                }
                if let Some(addr) = endpoint {
                    ui.label(text(addr.to_string(), 15., GREEN));
                }
            } else {
                if button(
                    ui,
                    l.get("保存并启动", "Save and start"),
                    BLUE,
                    Color::WHITE,
                ) {
                    if agent && !self.simulate {
                        self.confirm = Some(Confirm::Enable);
                    } else {
                        self.start();
                    }
                }
                if button(ui, l.get("仅保存", "Save"), TINT, BLUE) {
                    let result = self.save(false);
                    self.report(
                        result,
                        l.get("配置已保存到程序所在目录", "Saved beside Wakey.exe"),
                    );
                }
            }
            if !agent && button(ui, l.get("发送唤醒包", "Wake now"), TINT, BLUE) {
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
                        "已发送唤醒包，设备是否开机请另行确认。",
                        "Packet sent. Power state has not been verified.",
                    ),
                );
            }
        });
        if let Some((msg, color)) = &self.message {
            ui.label(text(msg, 14., *color));
        }
        ui.label(text(
            l.get(
                "最小化可保持运行，关闭窗口将停止两项服务。",
                "Minimize to keep running. Closing this window stops both services.",
            ),
            13.,
            SUBTLE,
        ));
    }

    fn dialog(&mut self, ctx: &Context, action: Confirm) {
        let l = self.lang;
        let r = egui::Modal::new("confirm".into())
            .frame(card())
            .show(ctx, |ui| {
                ui.set_width(365.);
                let (title, body) = match action {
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
                ui.label(text(title, 20., INK).strong());
                ui.label(body);
                ui.horizontal(|ui| {
                    if button(ui, l.get("取消", "Cancel"), CLOUD, INK) {
                        self.confirm = None;
                    }
                    if button(ui, l.get("确认", "Confirm"), RED, Color::WHITE) {
                        self.confirm = None;
                        match action {
                            Confirm::Enable => self.start(),
                            Confirm::Remove => {
                                self.devices.remove(self.selected);
                                self.selected = self.selected.min(self.devices.len() - 1);
                                self.message = Some((
                                    l.get("请保存以应用更改", "Save to apply changes").into(),
                                    SUBTLE,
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
                    self.message = Some((format!("{name}  {err:#}"), RED));
                    *slot = None;
                } else if was_starting && service.endpoint.is_some() {
                    self.message = Some((
                        format!("{name}  {}", self.lang.get("已启动", "started")),
                        GREEN,
                    ));
                }
            }
        }
        egui::SidePanel::left("navigation")
            .exact_width(216.)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(Color::WHITE)
                    .inner_margin(egui::Margin::symmetric(16, 24)),
            )
            .show(ctx, |ui| self.sidebar(ui));
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(CLOUD)
                    .inner_margin(egui::Margin::symmetric(30, 25)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.content(ui));
            });
        if let Some(action) = self.confirm {
            self.dialog(ctx, action);
        }
    }
}
