//! Draw the original setup orbits at the current DPI, independent of the launcher artwork.
use crate::widgets::flower;
use egui::{
    Align2, Color32 as Color, FontId, Pos2, Rect, Stroke, StrokeKind, Ui, epaint::CubicBezierShape,
    vec2,
};

pub fn paint(ui: &Ui, panel: Rect, base: Color) {
    let (sky, rings, accent, ink) = if ui.visuals().dark_mode {
        (
            Color::from_rgb(19, 28, 51),
            Color::from_rgb(36, 53, 93),
            Color::from_rgb(141, 177, 255),
            Color::from_rgb(219, 230, 255),
        )
    } else {
        (
            Color::from_rgb(232, 238, 255),
            Color::from_rgb(203, 218, 255),
            Color::from_rgb(57, 100, 216),
            Color::from_rgb(20, 45, 103),
        )
    };
    // Keep the old 314-point composition centered in the wider panel.
    let scale = panel.height() / 314.;
    let center = panel.center_top() + vec2(0., 120. * scale);
    let p = ui.painter().with_clip_rect(panel);
    p.rect_filled(panel, 28., sky);
    for r in [49., 67., 106., 127., 150., 174.] {
        p.circle_stroke(center, r * scale, Stroke::new(1.15 * scale, rings));
    }
    for (x, y, radius) in [
        (37., -80., 4.),
        (-60.5, -24.5, 2.5),
        (52.5, 41.5, 3.5),
        (-64., 136., 3.),
    ] {
        p.circle_filled(center + vec2(x, y) * scale, radius * scale, accent);
    }
    // Clip the outer arcs to the same rounded silhouette as the fill.
    p.rect_stroke(panel, 28., Stroke::new(12., base), StrokeKind::Outside);
    wink(ui, center, 76. * scale);
    p.text(
        center + vec2(0., 83. * scale),
        Align2::CENTER_CENTER,
        "Wakey",
        FontId::new(22. * scale, egui::FontFamily::Name("heading".into())),
        ink,
    );
}

fn wink(ui: &Ui, center: Pos2, size: f32) {
    // Preserve the Android ic_mascot.xml foreground, with the dashboard's scalloped edge.
    flower(ui, center, size, 0., Color::from_rgb(148, 179, 255));
    let p = ui.painter();
    let k = size / 72.;
    let at = |x: f32, y: f32| center + vec2(x - 54., y - 54.) * k;
    let ink = Color::from_rgb(9, 36, 97);
    let round_line = |a: Pos2, b: Pos2, width: f32, color: Color| {
        p.line_segment([a, b], Stroke::new(width * k, color));
        for point in [a, b] {
            p.circle_filled(point, width * k / 2., color);
        }
    };
    p.circle_filled(at(40.9, 41.2), 5.3 * k, ink);
    round_line(at(67.2, 34.1), at(59.3, 39.8), 4.5, ink);
    round_line(at(59.3, 39.8), at(68.2, 43.8), 4.5, ink);
    round_line(
        at(53.1, 49.5),
        at(54.7, 60.2),
        5.8,
        Color::from_rgb(7, 92, 255),
    );
    let left = at(38., 58.5);
    let bottom = at(55.6, 73.5);
    let right = at(69.7, 55.8);
    for points in [
        [left, at(38.8, 67.4), at(46.7, 74.7), bottom],
        [bottom, at(64.8, 72.3), at(70.9, 64.7), right],
    ] {
        p.add(CubicBezierShape::from_points_stroke(
            points,
            false,
            Color::TRANSPARENT,
            Stroke::new(7.2 * k, ink),
        ));
    }
    for point in [left, bottom, right] {
        p.circle_filled(point, 3.6 * k, ink);
    }
}
