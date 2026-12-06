use super::cr;
use crate::config::IconTheme;
use crate::ui::theme;
use eframe::egui::{vec2, Align2, CursorIcon, Response, Sense, Stroke, StrokeKind, Ui};

#[derive(Clone, Copy, PartialEq)]
pub enum Cap {
    Normal,
    /// Selected / emphasized: a stronger blue wash and glint edge.
    Primary,
}

/// Small illuminated capsule: 36 px, fully rounded, 6% blue wash and a hairline edge.
/// `orb` adds a small app-icon preview on the left (used by the icon picker).
pub fn capsule(ui: &mut Ui, label: &str, style: Cap, orb: Option<IconTheme>) -> Response {
    let galley = ui.painter().layout_no_wrap(label.to_owned(), theme::medium(14.0), theme::INK);
    let lead = if orb.is_some() { 26.0 } else { 0.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x + 32.0 + lead, 36.0), Sense::click());
    let t = ui.ctx().animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.15);
    let p = ui.painter();
    let (fill, edge) = match style {
        Cap::Normal => {
            (theme::layer(0.06 + 0.05 * t), theme::lerp(theme::edge(0.12), theme::with_alpha(theme::GLINT, 0.3), t))
        }
        Cap::Primary => (theme::rgba(152, 192, 239, 0.14 + 0.06 * t), theme::with_alpha(theme::GLINT, 0.38 + 0.1 * t)),
    };
    p.rect_filled(rect, cr(18.0), fill);
    p.rect_stroke(rect, cr(18.0), Stroke::new(1.0, edge), StrokeKind::Inside);
    let mut x = rect.left() + 16.0;
    if let Some(theme_) = orb {
        super::paint_orb(p, eframe::egui::pos2(x + 9.0, rect.center().y), 20.0, theme_, true);
        x += 26.0;
    }
    p.galley(eframe::egui::pos2(x, rect.center().y - galley.size().y / 2.0), galley, theme::INK);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Top navigation entry: ghost text, with the capsule treatment when selected.
pub fn nav_item(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let galley = ui.painter().layout_no_wrap(label.to_owned(), theme::medium(14.0), theme::INK);
    let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x + 32.0, 32.0), Sense::click());
    let t = ui.ctx().animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.15);
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, cr(16.0), theme::layer(0.06));
        p.rect_stroke(rect, cr(16.0), Stroke::new(1.0, theme::edge(0.12)), StrokeKind::Inside);
    }
    let color = if selected { theme::INK } else { theme::lerp(theme::MUTED, theme::INK, t) };
    p.text(rect.center(), Align2::CENTER_CENTER, label, theme::medium(14.0), color);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}
