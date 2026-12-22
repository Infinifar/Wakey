use eframe::egui::{self, Button, Color32 as Color, Frame, Margin, RichText, Stroke, Ui, vec2};

pub const BLUE: Color = Color::from_rgb(36, 91, 220);
pub const TINT: Color = Color::from_rgb(230, 239, 255);
pub const INK: Color = Color::from_rgb(25, 39, 69);
pub const SUBTLE: Color = Color::from_rgb(86, 103, 130);
pub const LINE: Color = Color::from_rgb(218, 227, 240);
pub const CLOUD: Color = Color::from_rgb(244, 247, 252);
pub const GREEN: Color = Color::from_rgb(16, 119, 94);
pub const RED: Color = Color::from_rgb(176, 52, 56);

#[derive(Clone, Copy)]
pub struct Language(pub bool);

impl Language {
    pub fn get(self, zh: &'static str, en: &'static str) -> &'static str {
        if self.0 { zh } else { en }
    }
}

pub fn configure(ctx: &egui::Context) -> bool {
    let mut style = egui::Style {
        visuals: egui::Visuals::light(),
        ..Default::default()
    };
    for (key, size) in [
        (egui::TextStyle::Body, 15.),
        (egui::TextStyle::Button, 15.),
        (egui::TextStyle::Small, 13.),
    ] {
        style
            .text_styles
            .insert(key, egui::FontId::proportional(size));
    }
    style.visuals.override_text_color = Some(INK);
    style.visuals.selection.bg_fill = TINT;
    style.visuals.selection.stroke = Stroke::new(1., BLUE);
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1., LINE);
    style.visuals.widgets.inactive.bg_fill = CLOUD;
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1., BLUE);
    style.visuals.widgets.inactive.corner_radius = 8.into();
    style.visuals.widgets.hovered.corner_radius = 8.into();
    style.visuals.widgets.active.corner_radius = 8.into();
    style.spacing.item_spacing = vec2(10., 9.);
    style.spacing.button_padding = vec2(17., 9.);
    style.spacing.interact_size.y = 32.;
    ctx.set_theme(egui::Theme::Light);
    ctx.set_style_of(egui::Theme::Light, style.clone());
    ctx.set_style_of(egui::Theme::Dark, style);

    let mut fonts = egui::FontDefinitions::default();
    let dir = std::path::PathBuf::from(
        std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()),
    )
    .join("Fonts");
    for name in ["msyh.ttc", "msyh.ttf", "msjh.ttc", "simsun.ttc"] {
        if let Ok(data) = std::fs::read(dir.join(name)) {
            fonts
                .font_data
                .insert("chinese".into(), egui::FontData::from_owned(data).into());
            for family in fonts.families.values_mut() {
                family.push("chinese".into());
            }
            ctx.set_fonts(fonts);
            return true;
        }
    }
    false
}

pub fn text(value: impl Into<String>, size: f32, color: Color) -> RichText {
    RichText::new(value).size(size).color(color)
}

pub fn card() -> Frame {
    Frame::new()
        .fill(Color::WHITE)
        .stroke(Stroke::new(1., LINE))
        .inner_margin(20)
        .corner_radius(18)
}

pub fn button(ui: &mut Ui, label: &str, fill: Color, color: Color) -> bool {
    ui.add(
        Button::new(text(label, 15., color))
            .min_size(vec2(90., 40.))
            .corner_radius(10)
            .stroke(Stroke::NONE)
            .fill(fill),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
    .clicked()
}

pub fn field(ui: &mut Ui, label: &str, value: &mut String, hint: &str) {
    ui.label(text(label, 14., SUBTLE));
    ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(hint)
            .desired_width(f32::INFINITY)
            .margin(Margin::symmetric(12, 10))
            .background_color(CLOUD),
    );
}

/// Paint symbols directly so selection never depends on an installed icon font.
pub fn action(ui: &mut Ui, id: &str, label: &str, selected: bool) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), 78.), egui::Sense::click());
    let p = ui.painter();
    let color = if selected { BLUE } else { SUBTLE };
    p.rect_filled(rect, 13., if selected { TINT } else { CLOUD });
    if response.hovered() || response.has_focus() || selected {
        p.rect_stroke(rect, 13., Stroke::new(1., BLUE), egui::StrokeKind::Inside);
    }
    let c = rect.center() - vec2(0., 12.);
    let pen = Stroke::new(2., color);
    let arc = |r: f32, from: f32, to: f32| {
        let points = (0..=32)
            .map(|i| c + egui::Vec2::angled(from + (to - from) * i as f32 / 32.) * r)
            .collect();
        p.add(egui::Shape::line(points, pen));
    };
    match id {
        "lock" => {
            p.rect_stroke(
                egui::Rect::from_center_size(c + vec2(0., 4.), vec2(16., 12.)),
                3.,
                pen,
                egui::StrokeKind::Middle,
            );
            p.rect_stroke(
                egui::Rect::from_center_size(c - vec2(0., 6.), vec2(10., 8.)),
                4.,
                pen,
                egui::StrokeKind::Middle,
            );
            p.circle_filled(c + vec2(0., 4.), 1.6, color);
        }
        "restart" => {
            arc(10., -1.55, 4.1);
            p.line_segment([c + vec2(0., -10.), c + vec2(4., -14.)], pen);
            p.line_segment([c + vec2(0., -10.), c + vec2(4., -6.)], pen);
        }
        "sleep" => {
            arc(10., 0.22, 4.5);
            p.add(egui::Shape::line(
                (0..=18)
                    .map(|i| {
                        c + vec2(7., -7.) + egui::Vec2::angled(3.46 - 2.2 * i as f32 / 18.) * 9.6
                    })
                    .collect(),
                pen,
            ));
        }
        _ => {
            arc(10., -1., 4.14);
            p.line_segment([c - vec2(0., 12.), c], pen);
        }
    }
    if selected {
        let t = rect.right_top() + vec2(-16., 16.);
        p.circle_filled(t, 8., BLUE);
        p.add(egui::Shape::line(
            vec![t + vec2(-4., 0.), t + vec2(-1., 3.), t + vec2(4., -3.)],
            Stroke::new(1.7, Color::WHITE),
        ));
    }
    p.text(
        rect.center() + vec2(0., 17.),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(15.),
        color,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

pub fn status(ui: &mut Ui, label: &str, on: bool) {
    let color = if on { GREEN } else { SUBTLE };
    let bg = if on {
        Color::from_rgb(219, 246, 235)
    } else {
        Color::from_rgb(232, 237, 246)
    };
    Frame::new()
        .fill(bg)
        .inner_margin(Margin::symmetric(12, 5))
        .corner_radius(15)
        .show(ui, |ui| {
            ui.label(text(format!("●  {label}"), 13., color));
        });
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Page {
    Computer,
    Bridge,
    Guide,
}

pub fn nav(ui: &mut Ui, label: &str, page: Page, selected: &mut Page) {
    let active = page == *selected;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), 46.), egui::Sense::click());
    if response.clicked() {
        *selected = page;
    }
    if active || response.hovered() {
        ui.painter()
            .rect_filled(rect, 12., if active { TINT } else { CLOUD });
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let color = if active { BLUE } else { INK };
    let p = ui.painter();
    let c = rect.left_center() + vec2(24., 0.);
    let line = Stroke::new(1.8, color);
    let seg = |x, y, xx, yy| p.line_segment([c + vec2(x, y), c + vec2(xx, yy)], line);
    match page {
        Page::Computer => {
            p.rect_stroke(
                egui::Rect::from_center_size(c - vec2(0., 2.), vec2(19., 13.)),
                3.,
                line,
                egui::StrokeKind::Middle,
            );
            seg(0., 5., 0., 8.);
            seg(-5., 8., 5., 8.);
        }
        Page::Bridge => {
            for i in [-1., 1.] {
                p.circle_stroke(c + vec2(i * 7., 6.), 3., line);
                seg(i * 5., 3., i * 1.5, -3.);
            }
            p.circle_stroke(c - vec2(0., 6.), 3., line);
        }
        Page::Guide => {
            p.circle_stroke(c, 9., line);
            seg(0., -1., 0., 5.);
            p.circle_filled(c - vec2(0., 4.), 1.2, color);
        }
    }
    p.text(
        rect.left_center() + vec2(47., 0.),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(16.),
        color,
    );
}
