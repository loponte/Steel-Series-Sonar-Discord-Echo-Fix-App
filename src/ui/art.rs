//! Miniature "circuit instrument" illustrations: orthogonal hairlines with 45° corner cuts,
//! dark beveled modules with a brighter upper rim, and a few luminous nodes.

use super::theme;
use super::widgets::cr;
use eframe::egui::{pos2, Align2, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};

/// A point in the art's own coordinate system (`sx`, `sy` are scale, `o` the origin).
fn pt(o: Pos2, s: f32, x: f32, y: f32) -> Pos2 {
    pos2(o.x + x * s, o.y + y * s)
}

pub fn wire(p: &Painter, o: Pos2, s: f32, pts: &[(f32, f32)], alpha: f32) {
    let points: Vec<Pos2> = pts.iter().map(|&(x, y)| pt(o, s, x, y)).collect();
    p.add(Shape::line(points, Stroke::new(1.0, theme::edge(alpha))));
}

pub fn dot(p: &Painter, c: Pos2, r: f32, alpha: f32) {
    p.circle_filled(c, r + 2.0, theme::with_alpha(theme::BLUE, alpha * 0.22));
    p.circle_filled(c, r, theme::with_alpha(theme::BLUE, alpha));
}

/// Dark module with a bright upper rim.
pub fn module(p: &Painter, rect: Rect, radius: f32, edge_alpha: f32) {
    p.rect_filled(rect, cr(radius), theme::NODE);
    p.rect_stroke(rect, cr(radius), Stroke::new(1.0, theme::with_alpha(theme::GLINT, edge_alpha)), StrokeKind::Inside);
    let y = rect.top() + 0.5;
    p.line_segment(
        [pos2(rect.left() + radius, y), pos2(rect.right() - radius, y)],
        Stroke::new(1.0, theme::with_alpha(theme::LIGHT, edge_alpha * 0.9)),
    );
}

/// Art for the language cards: circuit traces around a plaque with the language code.
pub fn language_emblem(p: &Painter, area: Rect, code: &str) {
    let o = pos2(area.center().x - 165.0, area.top());
    let w = |pts: &[(f32, f32)]| wire(p, o, 1.0, pts, 0.14);
    w(&[(0.0, 30.0), (64.0, 30.0), (80.0, 46.0), (112.0, 46.0)]);
    w(&[(0.0, 138.0), (80.0, 138.0), (96.0, 122.0), (112.0, 122.0)]);
    w(&[(330.0, 30.0), (266.0, 30.0), (250.0, 46.0), (218.0, 46.0)]);
    w(&[(330.0, 138.0), (250.0, 138.0), (234.0, 122.0), (218.0, 122.0)]);
    w(&[(165.0, 0.0), (165.0, 28.0)]);
    for (x, y, a) in [(112.0, 46.0, 0.7), (218.0, 46.0, 0.7), (112.0, 122.0, 0.5), (218.0, 122.0, 0.5)] {
        dot(p, pt(o, 1.0, x, y), 2.5, a);
    }
    let plaque = Rect::from_min_size(pt(o, 1.0, 125.0, 50.0), eframe::egui::vec2(80.0, 72.0));
    module(p, plaque, 18.0, 0.32);
    p.text(
        plaque.center() + eframe::egui::vec2(0.0, 1.0),
        Align2::CENTER_CENTER,
        code,
        theme::heading_semi(26.0),
        theme::BLUE,
    );
}
