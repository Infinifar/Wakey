use egui::{
    Align2, Color32 as Color, FontId, Frame, Margin, Painter, Pos2, Rect, RichText, Stroke, Ui,
    vec2,
};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy)]
pub struct Language(pub bool);
impl Language {
    pub fn get(self, zh: &'static str, en: &'static str) -> &'static str {
        if self.0 { zh } else { en }
    }
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Page {
    Computer,
    Bridge,
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub base: Color,
    pub surface: Color,
    pub inset: Color,
    pub ink: Color,
    pub muted: Color,
    pub primary: Color,
    pub on_primary: Color,
    pub container: Color,
    pub ring: Color,
    pub green: Color,
    pub red: Color,
}

const fn rgb(n: u32) -> Color {
    Color::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}

impl Palette {
    pub fn new(dark: bool) -> Self {
        if dark {
            Self {
                base: rgb(0x0d0d11),
                surface: rgb(0x1e1e25),
                inset: rgb(0x2b2c35),
                ink: rgb(0xf1f0f7),
                muted: rgb(0xbabccb),
                primary: rgb(0xb6caff),
                on_primary: rgb(0x082356),
                container: rgb(0x303e63),
                ring: rgb(0x728ac0),
                green: rgb(0x8adbba),
                red: rgb(0xffb4af),
            }
        } else {
            Self {
                base: rgb(0xf4f5fc),
                surface: Color::WHITE,
                inset: rgb(0xedf0f9),
                ink: rgb(0x1b2031),
                muted: rgb(0x525d76),
                primary: rgb(0x335cb8),
                on_primary: Color::WHITE,
                container: rgb(0xdce6ff),
                ring: rgb(0xa6bef6),
                green: rgb(0x0d7256),
                red: rgb(0xac3240),
            }
        }
    }

    pub fn of(ui: &Ui) -> Self {
        Self::new(ui.visuals().dark_mode)
    }

    pub fn card(self) -> Frame {
        Frame::new()
            .fill(self.surface)
            .inner_margin(24)
            .corner_radius(26)
    }
}

pub fn configure(ctx: &egui::Context) -> bool {
    configure_style(ctx, false)
}

pub fn configure_style(ctx: &egui::Context, headings: bool) -> bool {
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut style = egui::Style {
            visuals: if theme == egui::Theme::Dark {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            },
            ..Default::default()
        };
        let p = Palette::new(style.visuals.dark_mode);
        for (key, size) in [
            (egui::TextStyle::Body, 15.),
            (egui::TextStyle::Button, 15.),
            (egui::TextStyle::Small, 13.),
        ] {
            style.text_styles.insert(key, FontId::proportional(size));
        }
        let v = &mut style.visuals;
        v.override_text_color = Some(p.ink);
        v.window_fill = p.surface;
        v.window_corner_radius = 18.into();
        v.panel_fill = p.base;
        v.extreme_bg_color = p.inset;
        v.selection.bg_fill = p.container;
        v.selection.stroke = Stroke::new(1.5, p.primary);
        v.widgets.inactive.bg_stroke = Stroke::NONE;
        v.widgets.inactive.weak_bg_fill = p.inset;
        v.widgets.hovered.bg_stroke = Stroke::new(1., p.primary);
        v.widgets.hovered.weak_bg_fill = p.container;
        for w in [
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
        ] {
            w.corner_radius = 13.into();
            w.expansion = 0.;
        }
        style.spacing.item_spacing = vec2(10., 8.);
        style.spacing.button_padding = vec2(15., 9.);
        style.spacing.interact_size.y = 34.;
        ctx.set_style_of(theme, style);
    }

    let mut fonts = egui::FontDefinitions::default();
    let dir = std::path::PathBuf::from(
        std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()),
    )
    .join("Fonts");
    let mut chinese = false;
    for name in ["msyh.ttc", "msyh.ttf", "msjh.ttc", "simsun.ttc"] {
        if let Ok(data) = std::fs::read(dir.join(name)) {
            fonts
                .font_data
                .insert("chinese".into(), egui::FontData::from_owned(data).into());
            for family in fonts.families.values_mut() {
                family.push("chinese".into());
            }
            chinese = true;
            break;
        }
    }
    if headings {
        let family = egui::FontFamily::Proportional;
        if let Ok(data) = std::fs::read(dir.join("segoeui.ttf")) {
            fonts
                .font_data
                .insert("Segoe".into(), egui::FontData::from_owned(data).into());
            fonts
                .families
                .get_mut(&family)
                .unwrap()
                .insert(0, "Segoe".into());
        }
        let mut faces = vec![];
        for name in ["seguisb.ttf", "msyhbd.ttc", "msjhbd.ttc"] {
            if let Ok(data) = std::fs::read(dir.join(name)) {
                fonts
                    .font_data
                    .insert(name.into(), egui::FontData::from_owned(data).into());
                faces.push(name.into());
                if name != "seguisb.ttf" {
                    break;
                }
            }
        }
        faces.extend(fonts.families[&family].iter().cloned());
        fonts
            .families
            .insert(egui::FontFamily::Name("heading".into()), faces);
    }
    ctx.set_fonts(fonts);
    chinese
}

pub fn text(value: impl Into<String>, size: f32, color: Color) -> RichText {
    RichText::new(value).size(size).color(color)
}

pub fn area(parent: Rect, x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_min_size(parent.min + vec2(x, y), vec2(width, height))
}

pub fn surface(ui: &Ui, r: Rect) {
    ui.painter().rect_filled(r, 26., Palette::of(ui).surface);
}

pub fn label(ui: &Ui, origin: Pos2, value: &str, size: f32, color: Color) {
    ui.painter().text(
        origin,
        Align2::LEFT_CENTER,
        value,
        FontId::proportional(size),
        color,
    );
}

pub fn line(ui: &mut Ui, rect: Rect, value: &str, size: f32, color: Color) -> egui::Response {
    ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    )
    .add(egui::Label::new(text(value, size, color)).truncate())
}

// Vector symbols stay crisp at fractional Windows scaling, with no icon font required.
pub fn icon(p: &Painter, center: Pos2, id: &str, size: f32, color: Color) {
    let k = size / 24.;
    let at = |x: f32, y: f32| center + vec2(x - 12., y - 12.) * k;
    let pen = Stroke::new(k * if size >= 34. { 2.55 } else { 1.9 }, color);
    let path = |points: &[(f32, f32)]| {
        p.add(egui::Shape::line(
            points.iter().map(|&(x, y)| at(x, y)).collect(),
            pen,
        ));
    };
    let arc = |x: f32, y: f32, r: f32, from: f32, to: f32| {
        let points = (0..=40)
            .map(|i| at(x, y) + egui::Vec2::angled(from + (to - from) * i as f32 / 40.) * r * k)
            .collect();
        p.add(egui::Shape::line(points, pen));
    };
    let ring = |x, y, r: f32| {
        p.circle_stroke(at(x, y), r * k, pen);
    };
    let box_at = |x, y, w, h, r: f32| {
        p.rect_stroke(
            Rect::from_min_size(at(x, y), vec2(w, h) * k),
            r * k,
            pen,
            egui::StrokeKind::Middle,
        );
    };
    match id {
        "computer" => {
            box_at(2., 4., 20., 13., 2.4);
            path(&[(12., 17.), (12., 21.)]);
            path(&[(7., 21.), (17., 21.)]);
        }
        "network" => {
            box_at(9., 2., 6., 6., 0.8);
            box_at(2., 16., 6., 6., 0.8);
            box_at(16., 16., 6., 6., 0.8);
            path(&[(12., 8.), (12., 12.)]);
            path(&[(5., 16.), (5., 12.), (19., 12.), (19., 16.)]);
        }
        "signal" => {
            for r in [5., 10., 15.] {
                arc(12., 20., r, -2.32, -0.82);
            }
            p.circle_filled(at(12., 20.), 1.6 * k, color);
        }
        "settings" => {
            for (x, y) in [(5., 8.), (12., 16.), (19., 10.)] {
                path(&[(x, 3.), (x, y - 2.4)]);
                ring(x, y, 2.4);
                path(&[(x, y + 2.4), (x, 21.)]);
            }
        }
        "close" => {
            path(&[(5., 5.), (19., 19.)]);
            path(&[(5., 19.), (19., 5.)]);
        }
        "minimize" => path(&[(4., 12.), (20., 12.)]),
        "next" => {
            path(&[(13., 5.), (20., 12.), (13., 19.)]);
            path(&[(4., 12.), (20., 12.)]);
        }
        "back" => {
            path(&[(11., 4.), (3., 12.), (11., 20.)]);
            path(&[(3., 12.), (21., 12.)]);
        }
        "add" => {
            path(&[(4., 12.), (20., 12.)]);
            path(&[(12., 4.), (12., 20.)]);
        }
        "folder" => {
            path(&[
                (2., 7.),
                (2., 5.),
                (9., 5.),
                (12., 8.),
                (22., 8.),
                (22., 20.),
                (2., 20.),
                (2., 7.),
            ]);
        }
        "sun" => {
            ring(12., 12., 4.5);
            for i in 0..8 {
                let d = egui::Vec2::angled(TAU * i as f32 / 8.) * k;
                p.line_segment([center + d * 7.5, center + d * 10.5], pen);
            }
        }
        "copy" => {
            box_at(8., 7., 12., 15., 2.);
            path(&[(15., 4.), (15., 2.), (4., 2.), (4., 17.), (5., 17.)]);
        }
        "key" => {
            ring(7., 12., 4.5);
            path(&[(11.5, 12.), (22., 12.), (22., 16.)]);
            path(&[(18., 12.), (18., 15.)]);
        }
        "shield" => {
            path(&[
                (12., 2.),
                (20., 5.),
                (20., 11.),
                (19., 15.),
                (16., 19.),
                (12., 22.),
                (8., 19.),
                (5., 15.),
                (4., 11.),
                (4., 5.),
                (12., 2.),
            ]);
            path(&[(8., 11.), (11., 14.), (16., 9.)]);
        }
        "lock" => {
            box_at(5., 10., 14., 11., 2.);
            arc(12., 7., 4., PI, TAU);
            path(&[(8., 7.), (8., 10.)]);
            path(&[(16., 7.), (16., 10.)]);
            p.circle_filled(at(12., 15.5), 1.35 * k, color);
        }
        "restart" => {
            arc(12., 12., 8.8, -PI / 2., 3.85);
            path(&[(15.5, 0.5), (12., 3.2), (15.5, 6.6)]);
        }
        "sleep" => {
            arc(12., 12., 9., 0.26, 4.45);
            arc(18., 6., 9., 3.4, 1.31);
        }
        "shutdown" => {
            arc(12., 12.7, 8.6, -0.96, PI + 0.96);
            path(&[(12., 2.), (12., 12.)]);
            for y in [2., 12.] {
                p.circle_filled(at(12., y), pen.width * 0.5, color);
            }
            for a in [-0.96, PI + 0.96] {
                p.circle_filled(
                    at(12., 12.7) + egui::Vec2::angled(a) * 8.6 * k,
                    pen.width * 0.5,
                    color,
                );
            }
        }
        "check" => {
            path(&[(4., 12.), (10., 17.), (20., 6.)]);
        }
        "trash" => {
            path(&[(3., 6.), (21., 6.)]);
            path(&[(9., 3.), (15., 3.)]);
            path(&[(6., 6.), (7., 21.), (17., 21.), (18., 6.)]);
            path(&[(10., 10.), (10., 17.)]);
            path(&[(14., 10.), (14., 17.)]);
        }
        _ => {}
    }
}

pub fn hit(ui: &mut Ui, rect: Rect, title: &str) -> egui::Response {
    let r = ui.interact(rect, ui.next_auto_id(), egui::Sense::click());
    ui.skip_ahead_auto_ids(1);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), title));
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn focus(ui: &Ui, response: &egui::Response, radius: f32) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect,
            radius,
            Stroke::new(2., Palette::of(ui).primary),
            egui::StrokeKind::Inside,
        );
    }
}

pub fn pill(ui: &mut Ui, r: Rect, title: &str, bg: Color, fg: Color) -> bool {
    let resp = hit(ui, r, title);
    let hover = if resp.is_pointer_button_down_on() {
        0.18
    } else if resp.hovered() {
        0.09
    } else {
        0.
    };
    let p = ui.painter();
    p.rect_filled(r, r.height() / 2., bg.lerp_to_gamma(fg, hover));
    p.text(
        r.center(),
        Align2::CENTER_CENTER,
        title,
        FontId::proportional(15.),
        fg,
    );
    focus(ui, &resp, r.height() / 2.);
    resp.clicked()
}

pub fn tool(ui: &mut Ui, r: Rect, id: &str, title: &str) -> bool {
    let c = Palette::of(ui);
    let resp = hit(ui, r, title);
    let bg = if resp.hovered() {
        c.container
    } else {
        c.surface
    };
    ui.painter().rect_filled(r, r.height() / 2., bg);
    icon(
        ui.painter(),
        r.center(),
        id,
        21.,
        if id == "trash" { c.red } else { c.ink },
    );
    focus(ui, &resp, r.height() / 2.);
    resp.on_hover_text(title).clicked()
}

pub fn field(ui: &mut Ui, rect: Rect, title: &str, value: &mut String, hint: &str) {
    let c = Palette::of(ui);
    let caption = line(
        ui,
        area(rect, 1., 0., rect.width() - 1., 18.),
        title,
        14.,
        c.muted,
    );
    let edit = egui::TextEdit::singleline(value)
        .font(FontId::proportional(16.))
        .hint_text(hint)
        .desired_width(rect.width())
        .margin(Margin::symmetric(13, 11))
        .background_color(c.inset);
    ui.place(rect.shrink2(vec2(0., 12.)).translate(vec2(0., 12.)), edit)
        .labelled_by(caption.id);
}

pub fn toggle(ui: &mut Ui, rect: Rect, title: &str, on: &mut bool) {
    let c = Palette::of(ui);
    let mut r = hit(ui, rect, title);
    if r.clicked() {
        *on = !*on;
        r.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(r.id, *on, 0.14);
    ui.painter()
        .rect_filled(rect, 16., c.muted.lerp_to_gamma(c.primary, t));
    ui.painter().circle_filled(
        rect.left_center() + vec2(16. + 23. * t, 0.),
        9. + 2. * t,
        c.surface.lerp_to_gamma(c.on_primary, t),
    );
    focus(ui, &r, 16.);
}

pub fn action(ui: &mut Ui, rect: Rect, id: &str, title: &str, selected: bool) -> bool {
    let c = Palette::of(ui);
    let r = hit(ui, rect, title);
    let t = ui.ctx().animate_bool_with_time(r.id, selected, 0.14);
    let bg = c.surface.lerp_to_gamma(c.container, t);
    let fg = c.ink.lerp_to_gamma(c.primary, t);
    let p = ui.painter();
    p.rect_filled(
        rect,
        24.,
        if r.hovered() {
            bg.lerp_to_gamma(fg, 0.07)
        } else {
            bg
        },
    );
    icon(p, rect.center() - vec2(0., 12.), id, 27., fg);
    p.text(
        rect.center() + vec2(0., 18.),
        Align2::CENTER_CENTER,
        title,
        FontId::proportional(15.),
        fg,
    );
    if selected {
        let center = rect.right_top() + vec2(-19., 19.);
        p.circle_filled(center, 8., c.primary);
        icon(p, center, "check", 12., c.on_primary);
    }
    focus(ui, &r, 24.);
    r.clicked()
}

// Same polar equation and layer ratio as Android. A triangle fan handles the
// concave troughs correctly on the CPU renderer, with a one-pixel AA fringe.
pub(crate) fn flower(ui: &Ui, center: Pos2, width: f32, turn: f32, fill: Color) {
    const STEPS: u32 = 240;
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, fill);
    for i in 0..STEPS {
        let a = TAU * i as f32 / STEPS as f32;
        let r = width * (0.475 + 0.022 * (12. * a).cos());
        let v = egui::Vec2::angled(a + turn);
        mesh.colored_vertex(center + v * r, fill);
        mesh.colored_vertex(
            center + v * (r + 1.2 / ui.ctx().pixels_per_point()),
            Color::TRANSPARENT,
        );
        let j = i * 2 + 1;
        let n = (j + 1) % (2 * STEPS) + 1;
        mesh.add_triangle(0, j, n);
        mesh.add_triangle(j, j + 1, n);
        mesh.add_triangle(n, j + 1, n + 1);
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}

pub fn power(ui: &mut Ui, rect: Rect, title: &str, stop: bool) -> bool {
    let c = Palette::of(ui);
    let r = hit(ui, rect, title);
    let inside = |p: Pos2| p.distance(rect.center()) <= rect.width() * 0.5;
    let hovered = r.hover_pos().is_some_and(inside);
    let t = ui.ctx().animate_bool_with_time(r.id, hovered, 0.16);
    let size = rect.width()
        * if r.is_pointer_button_down_on() {
            0.95
        } else {
            1. + 0.025 * t
        };
    let (fill, ink, ring) = if stop {
        (c.red, c.base, c.red.lerp_to_gamma(c.base, 0.48))
    } else {
        (c.primary, c.on_primary, c.ring)
    };
    let center = rect.center();
    flower(ui, center, size, t * 0.13, ring);
    flower(ui, center, size * 140. / 170., -t * 0.13, fill);
    icon(ui.painter(), center - vec2(0., 14.), "shutdown", 46., ink);
    ui.painter().text(
        center + vec2(0., 26.),
        Align2::CENTER_CENTER,
        title,
        FontId::proportional((size / 11.).min(16.)),
        ink,
    );
    focus(ui, &r, size / 2.);
    r.clicked() && r.interact_pointer_pos().is_none_or(inside)
}
