//! Draw the original setup orbits at the current DPI, using the shared launcher artwork.
use egui::{
    Align2, Color32 as Color, FontId, Pos2, Rect, Stroke, StrokeKind, TextureHandle, Ui, vec2,
};

pub fn paint(ui: &Ui, panel: Rect, base: Color, mascot: &TextureHandle) {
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
    egui::Image::new(mascot).paint_at(ui, Rect::from_center_size(center, vec2(76., 76.) * scale));
    p.text(
        center + vec2(0., 83. * scale),
        Align2::CENTER_CENTER,
        "Wakey",
        FontId::new(22. * scale, egui::FontFamily::Name("heading".into())),
        ink,
    );
}
