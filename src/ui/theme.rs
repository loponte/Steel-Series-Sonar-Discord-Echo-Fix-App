//! Design tokens (colors, fonts) taken from the "luminous circuit theater" reference:
//! near-black canvas, icy blue ink, translucent blue-white layers at 1-12% opacity.

use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId};
use std::sync::Arc;

pub const CANVAS: Color32 = Color32::from_rgb(5, 6, 15);
pub const INK: Color32 = Color32::from_rgb(209, 228, 250);
pub const LIGHT: Color32 = Color32::from_rgb(216, 236, 248);
pub const BLUE: Color32 = Color32::from_rgb(152, 192, 239);
pub const GLINT: Color32 = Color32::from_rgb(194, 204, 255);
pub const QUOTE: Color32 = Color32::from_rgb(199, 211, 234);
pub const BODY: Color32 = Color32::from_rgb(157, 167, 186);
pub const MUTED: Color32 = Color32::from_rgb(129, 137, 155);
pub const WASH: Color32 = Color32::from_rgb(16, 18, 29);
pub const NODE: Color32 = Color32::from_rgb(11, 13, 25);
pub const BAD: Color32 = Color32::from_rgb(230, 166, 180);

/// Blue-white layer with the given opacity (0..=1) over the canvas.
pub fn layer(alpha: f32) -> Color32 {
    rgba(186, 214, 247, alpha)
}

/// Hairline edge, `alpha` around 0.06-0.12.
pub fn edge(alpha: f32) -> Color32 {
    rgba(186, 207, 247, alpha)
}

pub fn rgba(r: u8, g: u8, b: u8, alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, (alpha.clamp(0.0, 1.0) * 255.0).round() as u8)
}

pub fn with_alpha(c: Color32, alpha: f32) -> Color32 {
    rgba(c.r(), c.g(), c.b(), alpha)
}

pub fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

// Font families
pub fn body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("medium".into()))
}
/// Rounded grotesk used for headings (Manrope Medium).
pub fn heading(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("heading".into()))
}
pub fn heading_semi(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("heading-semi".into()))
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::empty();
    let mut add = |name: &str, bytes: &'static [u8]| {
        fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    };
    add("inter", include_bytes!("../../assets/fonts/Inter-Regular.ttf"));
    add("inter-medium", include_bytes!("../../assets/fonts/Inter-Medium.ttf"));
    add("manrope", include_bytes!("../../assets/fonts/Manrope-Medium.ttf"));
    add("manrope-semi", include_bytes!("../../assets/fonts/Manrope-SemiBold.ttf"));
    let family = |fonts: &mut FontDefinitions, f: FontFamily, font: &str| {
        fonts.families.insert(f, vec![font.to_owned()]);
    };
    family(&mut fonts, FontFamily::Proportional, "inter");
    family(&mut fonts, FontFamily::Monospace, "inter");
    family(&mut fonts, FontFamily::Name("medium".into()), "inter-medium");
    family(&mut fonts, FontFamily::Name("heading".into()), "manrope");
    family(&mut fonts, FontFamily::Name("heading-semi".into()), "manrope-semi");
    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = CANVAS;
    visuals.window_fill = CANVAS;
    visuals.override_text_color = Some(BODY);
    ctx.set_visuals(visuals);
}
