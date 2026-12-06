//! Miniature "circuit instrument" illustrations: orthogonal hairlines with 45° corner cuts,
//! dark beveled modules with a brighter upper rim, and a few luminous nodes.

use super::theme;
use super::widgets::cr;
use crate::config::Mode;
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

/// Art for the protection-mode tiles (designed on a 262x146 canvas).
pub fn mode_art(p: &Painter, area: Rect, mode: Mode) {
    let s = (area.width() / 262.0).min(area.height() / 146.0);
    let o = pos2(area.center().x - 131.0 * s, area.top() + 4.0 * s);
    let w = |pts: &[(f32, f32)]| wire(p, o, s, pts, 0.18);
    let node = Rect::from_min_size(pt(o, s, 96.0, 38.0), eframe::egui::vec2(70.0 * s, 56.0 * s));
    match mode {
        Mode::Microphone => {
            w(&[(0.0, 40.0), (70.0, 40.0), (86.0, 56.0), (112.0, 56.0)]);
            w(&[(262.0, 40.0), (192.0, 40.0), (176.0, 56.0), (150.0, 56.0)]);
            w(&[(131.0, 94.0), (131.0, 120.0), (60.0, 120.0), (48.0, 108.0)]);
            p.circle_stroke(pt(o, s, 40.0, 108.0), 3.0 * s, Stroke::new(1.0, theme::edge(0.28)));
            module(p, node, 12.0 * s, 0.28);
            p.circle_stroke(pt(o, s, 131.0, 66.0), 14.0 * s, Stroke::new(1.0, theme::edge(0.18)));
            dot(p, pt(o, s, 131.0, 66.0), 5.0 * s, 1.0);
        }
        Mode::Headset => {
            w(&[(0.0, 106.0), (70.0, 106.0), (86.0, 90.0), (112.0, 90.0)]);
            w(&[(262.0, 106.0), (192.0, 106.0), (176.0, 90.0), (150.0, 90.0)]);
            module(p, node, 12.0 * s, 0.28);
            let arc: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let a = std::f32::consts::PI * (1.0 + i as f32 / 16.0);
                    pt(o, s, 131.0 + 19.0 * a.cos(), 74.0 + 19.0 * a.sin())
                })
                .collect();
            p.add(Shape::line(arc, Stroke::new(2.0 * s, theme::BLUE)));
            for x in [108.0, 147.0] {
                let r = Rect::from_min_size(pt(o, s, x, 72.0), eframe::egui::vec2(7.0 * s, 14.0 * s));
                p.rect_filled(r.expand(2.0), cr(4.0), theme::with_alpha(theme::BLUE, 0.2));
                p.rect_filled(r, cr(3.0 * s), theme::BLUE);
            }
        }
        Mode::Both => {
            w(&[(0.0, 40.0), (64.0, 40.0), (80.0, 56.0), (112.0, 56.0)]);
            w(&[(0.0, 106.0), (64.0, 106.0), (80.0, 90.0), (112.0, 90.0)]);
            w(&[(262.0, 73.0), (190.0, 73.0)]);
            module(p, node, 12.0 * s, 0.28);
            p.circle_stroke(pt(o, s, 131.0, 66.0), 19.0 * s, Stroke::new(1.0, theme::edge(0.28)));
            dot(p, pt(o, s, 120.0, 66.0), 4.5 * s, 1.0);
            dot(p, pt(o, s, 142.0, 66.0), 4.5 * s, 1.0);
        }
    }
}
