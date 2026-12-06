use super::cr;
use crate::ui::theme;
use eframe::egui::{pos2, vec2, CursorIcon, Response, Sense, Stroke, StrokeKind, Ui};

/// 44x26 switch. Returns the response; `value` is flipped by the caller on click.
pub fn toggle(ui: &mut Ui, value: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(44.0, 26.0), Sense::click());
    let t = ui.ctx().animate_bool_with_time(resp.id.with("on"), value, 0.18);
    let p = ui.painter();
    let fill = theme::lerp(theme::layer(0.06), theme::rgba(152, 192, 239, 0.22), t);
    let edge = theme::lerp(theme::edge(0.16), theme::with_alpha(theme::GLINT, 0.5), t);
    p.rect_filled(rect, cr(13.0), fill);
    p.rect_stroke(rect, cr(13.0), Stroke::new(1.0, edge), StrokeKind::Inside);
    let x = rect.left() + 13.0 + 18.0 * t;
    let knob = pos2(x, rect.center().y);
    p.circle_filled(knob, 9.0, theme::lerp(theme::MUTED, theme::BLUE, t));
    p.circle_filled(pos2(x - 2.5, knob.y - 2.5), 3.0, theme::with_alpha(theme::LIGHT, 0.55 * t));
    resp.on_hover_cursor(CursorIcon::PointingHand)
}
