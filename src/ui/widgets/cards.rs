use super::cr;
use crate::config::Mode;
use crate::ui::{art, theme};
use eframe::egui::{
    pos2, vec2, Align2, CursorIcon, Frame, Margin, Mesh, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui,
};

/// Large translucent choice card (28 px corners, lit from the upper rim).
/// `paint_art` draws into the upper area; the title/sub-title sit at the bottom.
pub fn glass_card(
    ui: &mut Ui,
    size: eframe::egui::Vec2,
    title: &str,
    sub: &str,
    selected: bool,
    paint_art: impl FnOnce(&eframe::egui::Painter, Rect),
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let t = ui.ctx().animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.45);
    let p = ui.painter();
    p.rect_filled(rect, cr(28.0), theme::edge(0.02 + 0.022 * t));
    // inner light descending from the top edge (vertical gradient quad)
    let (top, fade) = (theme::rgba(168, 216, 245, 0.05 + 0.03 * t), theme::rgba(168, 216, 245, 0.0));
    let mut glow = Mesh::default();
    for (pos, color) in [
        (pos2(rect.left() + 20.0, rect.top() + 2.0), top),
        (pos2(rect.right() - 20.0, rect.top() + 2.0), top),
        (pos2(rect.right() - 20.0, rect.top() + 90.0), fade),
        (pos2(rect.left() + 20.0, rect.top() + 90.0), fade),
    ] {
        glow.colored_vertex(pos, color);
    }
    glow.add_triangle(0, 1, 2);
    glow.add_triangle(0, 2, 3);
    p.add(Shape::mesh(glow));
    let edge = if selected { theme::with_alpha(theme::GLINT, 0.55) } else { theme::edge(0.1 + 0.08 * t) };
    p.rect_stroke(rect, cr(28.0), Stroke::new(1.0, edge), StrokeKind::Inside);
    p.line_segment(
        [pos2(rect.left() + 28.0, rect.top() + 1.0), pos2(rect.right() - 28.0, rect.top() + 1.0)],
        Stroke::new(1.0, theme::rgba(216, 236, 248, 0.2 + 0.1 * t)),
    );
    for (dx, dy) in [(12.0, 12.0), (size.x - 12.0, 12.0)] {
        art::dot(p, rect.min + vec2(dx, dy), 1.5, 0.6);
    }
    paint_art(&p.with_clip_rect(rect), Rect::from_min_max(rect.min, pos2(rect.max.x, rect.max.y - 84.0)));
    p.text(
        pos2(rect.center().x, rect.bottom() - 52.0),
        Align2::CENTER_CENTER,
        title,
        theme::heading(26.0),
        theme::LIGHT,
    );
    p.text(pos2(rect.center().x, rect.bottom() - 26.0), Align2::CENTER_CENTER, sub, theme::body(14.0), theme::MUTED);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Mode picker tile (microphone / headset / both) with its miniature instrument.
pub fn mode_tile(
    ui: &mut Ui,
    size: eframe::egui::Vec2,
    mode: Mode,
    title: &str,
    desc: Option<&str>,
    badge: Option<&str>,
    selected: bool,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let t = ui.ctx().animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.3);
    let p = ui.painter();
    let fill = if selected { theme::layer(0.035) } else { theme::layer(0.01 + 0.015 * t) };
    p.rect_filled(rect, cr(16.0), fill);
    let edge = if selected { theme::with_alpha(theme::GLINT, 0.5) } else { theme::edge(0.06 + 0.06 * t) };
    p.rect_stroke(rect, cr(16.0), Stroke::new(1.0, edge), StrokeKind::Inside);
    let text_h = if desc.is_some() { 66.0 } else { 44.0 };
    art::mode_art(&p.with_clip_rect(rect), Rect::from_min_max(rect.min, pos2(rect.max.x, rect.max.y - text_h)), mode);
    let title_y = rect.bottom() - if desc.is_some() { 42.0 } else { 22.0 };
    p.text(pos2(rect.center().x, title_y), Align2::CENTER_CENTER, title, theme::heading(16.0), theme::LIGHT);
    if let Some(d) = desc {
        p.text(pos2(rect.center().x, rect.bottom() - 20.0), Align2::CENTER_CENTER, d, theme::body(13.0), theme::MUTED);
    }
    if let Some(b) = badge {
        let g = p.layout_no_wrap(b.to_owned(), theme::body(12.0), theme::INK);
        let r = Rect::from_min_size(
            pos2(rect.right() - 12.0 - g.size().x - 18.0, rect.top() + 12.0),
            vec2(g.size().x + 18.0, 22.0),
        );
        p.rect_filled(r, cr(11.0), theme::layer(0.06));
        p.rect_stroke(r, cr(11.0), Stroke::new(1.0, theme::edge(0.12)), StrokeKind::Inside);
        p.galley(pos2(r.left() + 9.0, r.center().y - g.size().y / 2.0), g, theme::INK);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Statistic tile: muted label above a large value.
pub fn stat_tile(ui: &mut Ui, label: &str, value: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(216.0, 82.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, cr(16.0), theme::layer(0.01));
    p.rect_stroke(rect, cr(16.0), Stroke::new(1.0, theme::edge(0.07)), StrokeKind::Inside);
    p.text(rect.min + vec2(18.0, 24.0), Align2::LEFT_CENTER, label, theme::body(13.0), theme::MUTED);
    p.text(rect.min + vec2(18.0, 56.0), Align2::LEFT_CENTER, value, theme::heading(24.0), theme::LIGHT);
}

/// Frame for grouped rows (preferences list): hairline edge, 16 px corners.
pub fn panel_frame() -> Frame {
    Frame::NONE
        .fill(theme::layer(0.01))
        .stroke(Stroke::new(1.0, theme::edge(0.07)))
        .corner_radius(cr(16.0))
        .inner_margin(Margin::symmetric(22, 16))
}
