use crate::config::IconTheme;
use crate::icons;
use eframe::egui::{Color32, Painter, Pos2, Stroke};

fn c(rgb: icons::Rgb) -> Color32 {
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

/// Paints the app orb (same geometry as the tray icon) with `diameter`.
pub fn paint_orb(painter: &Painter, center: Pos2, diameter: f32, theme_: IconTheme, active: bool) {
    let pal = icons::palette(theme_, active);
    let d = diameter;
    painter.circle_filled(center, icons::R_OUT * d, c(icons::CANVAS));
    let mid = (icons::R_OUT + icons::R_RING_IN) / 2.0 * d;
    painter.circle_stroke(center, mid, Stroke::new((icons::R_OUT - icons::R_RING_IN) * d, c(pal.ring)));
    painter.circle_filled(center, icons::R_CORE * d, c(pal.core));
    let spot = Pos2::new(center.x - icons::R_CORE * 0.38 * d, center.y - icons::R_CORE * 0.42 * d);
    painter.circle_filled(spot, icons::R_SPOT * d, c(pal.spot));
}
