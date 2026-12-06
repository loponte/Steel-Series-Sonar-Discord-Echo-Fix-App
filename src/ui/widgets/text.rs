use crate::ui::theme;
use eframe::egui::{pos2, vec2, Align2, Color32, Mesh, RichText, Shape, Ui};

/// Sentence-case label flanked by two short rules that fade away from the text.
pub fn eyebrow(ui: &mut Ui, text: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), eframe::egui::Sense::hover());
    let p = ui.painter();
    let r = p.text(rect.center(), Align2::CENTER_CENTER, text, theme::body(14.0), theme::MUTED);
    for dir in [-1.0f32, 1.0] {
        let near = if dir < 0.0 { r.left() - 24.0 } else { r.right() + 24.0 };
        let far = near + dir * 56.0;
        let (a, b) = if dir < 0.0 { (far, near) } else { (near, far) };
        let mut mesh = Mesh::default();
        let (c_far, c_near) = (theme::edge(0.0), theme::edge(0.14));
        let (ca, cb) = if dir < 0.0 { (c_far, c_near) } else { (c_near, c_far) };
        let y = rect.center().y;
        mesh.colored_vertex(pos2(a, y), ca);
        mesh.colored_vertex(pos2(b, y), cb);
        mesh.colored_vertex(pos2(b, y + 1.0), cb);
        mesh.colored_vertex(pos2(a, y + 1.0), ca);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        p.add(Shape::mesh(mesh));
    }
}

/// Luminous heading: Manrope Medium, light-to-blue vertical gradient (approximated line by
/// line since egui cannot clip a gradient to glyphs), with a faint cool glow behind it.
pub fn heading(ui: &mut Ui, text: &str, size: f32) {
    let line_h = size * 1.16;
    let lines: Vec<&str> = text.split('\n').collect();
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), line_h * lines.len() as f32 + 6.0),
        eframe::egui::Sense::hover(),
    );
    let p = ui.painter();
    let n = lines.len().max(1) as f32;
    for (i, line) in lines.iter().enumerate() {
        let t = if n > 1.0 { i as f32 / (n - 1.0) } else { 0.0 };
        let color = theme::lerp(theme::LIGHT, theme::BLUE, t * 0.85);
        let pos = pos2(rect.center().x, rect.top() + line_h * (i as f32 + 0.5));
        for (dy, a) in [(2.0, 0.05), (4.0, 0.03)] {
            p.text(
                pos + vec2(0.0, dy),
                Align2::CENTER_CENTER,
                line,
                theme::heading(size),
                theme::with_alpha(theme::BLUE, a),
            );
        }
        p.text(pos, Align2::CENTER_CENTER, line, theme::heading(size), color);
    }
}

/// Centered, wrapped supporting copy.
pub fn paragraph(ui: &mut Ui, text: &str, max_width: f32, color: Color32) {
    ui.scope(|ui| {
        ui.set_max_width(max_width);
        ui.label(RichText::new(text).font(theme::body(16.0)).color(color));
    });
}
