//! The page atmosphere: overhead light + faint construction lattice fading into the canvas.

use super::theme;
use eframe::egui::{epaint::Vertex, pos2, Mesh, Painter, Rect, Shape, Stroke};

pub fn paint(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 0.0, theme::CANVAS);

    // Overhead spotlight: a radial gradient fan centered above the top edge.
    let center = pos2(rect.center().x, rect.top() - 10.0);
    let (rx, ry) = (rect.width() * 0.62, rect.height() * 0.5);
    let mut mesh = Mesh::default();
    let tip = theme::rgba(124, 145, 182, 0.26);
    let none = theme::rgba(124, 145, 182, 0.0);
    mesh.vertices.push(Vertex { pos: center, uv: Default::default(), color: tip });
    const N: u32 = 48;
    for i in 0..=N {
        let a = std::f32::consts::PI * i as f32 / N as f32; // lower half only
        mesh.vertices.push(Vertex {
            pos: pos2(center.x + rx * a.cos(), center.y + ry * a.sin()),
            uv: Default::default(),
            color: none,
        });
    }
    for i in 1..=N {
        mesh.indices.extend_from_slice(&[0, i, i + 1]);
    }
    painter.add(Shape::mesh(mesh));

    // Construction lattice: hairlines that fade with distance from the top center.
    let fade = |p: eframe::egui::Pos2| {
        let dx: f32 = (p.x - rect.center().x) / (rect.width() * 0.5);
        let dy = (p.y - rect.top()) / (rect.height() * 0.8);
        (1.0 - (dx * dx * 0.6 + dy * dy).sqrt()).clamp(0.0, 1.0)
    };
    let mut y = rect.top() + 120.0;
    while y < rect.bottom() {
        let mut x = rect.left();
        while x < rect.right() {
            let a = fade(pos2(x + 20.0, y)) * 0.07;
            if a > 0.004 {
                painter.line_segment([pos2(x, y), pos2(x + 40.0, y)], Stroke::new(1.0, theme::edge(a)));
            }
            x += 40.0;
        }
        y += 120.0;
    }
    let mut x = rect.center().x - 160.0 * (rect.width() / 320.0).floor().max(1.0);
    while x < rect.right() {
        let mut y = rect.top();
        while y < rect.bottom() {
            let a = fade(pos2(x, y + 20.0)) * 0.07;
            if a > 0.004 {
                painter.line_segment([pos2(x, y), pos2(x, y + 40.0)], Stroke::new(1.0, theme::edge(a)));
            }
            y += 40.0;
        }
        x += 160.0;
    }
}
