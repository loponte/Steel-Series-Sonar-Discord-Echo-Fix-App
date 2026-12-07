//! Reusable painted widgets of the design system.

mod capsule;
mod cards;
mod orb;
mod text;
mod toggle;

pub use capsule::{capsule, nav_item, Cap};
pub use cards::{glass_card, mode_tile, panel_frame, stat_tile};
pub use orb::paint_orb;
pub use text::{eyebrow, heading, paragraph};
pub use toggle::toggle;

use eframe::egui::CornerRadius;

/// Corner radius from a float (egui stores radii as `u8`).
pub fn cr(r: f32) -> CornerRadius {
    CornerRadius::same(r.round().clamp(0.0, 255.0) as u8)
}

/// Run `f` with the horizontal item spacing set to `gap`, centered as a group of
/// `total_width` inside the available width.
pub fn centered_row(ui: &mut eframe::egui::Ui, total_width: f32, gap: f32, f: impl FnOnce(&mut eframe::egui::Ui)) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        ui.add_space(((ui.available_width() - total_width) / 2.0).max(0.0));
        f(ui);
    });
}
