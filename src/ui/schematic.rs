//! The dashboard centerpiece: Discord -> Sonar chip -> microphone / headset, with light
//! pulses running along the traces while protection is on.

use super::{art, theme};
use eframe::egui::{pos2, vec2, Align2, Mesh, Painter, Pos2, Rect, Shape, Stroke, Ui};

const W: f32 = 760.0;
const H: f32 = 230.0;

pub struct Labels<'a> {
    pub discord: &'a str,
    pub chip_state: &'a str,
    pub mic: &'a str,
    pub output: &'a str,
}

fn length(pts: &[Pos2]) -> f32 {
    pts.windows(2).map(|w| (w[1] - w[0]).length()).sum()
}

fn point_at(pts: &[Pos2], mut d: f32) -> Pos2 {
    for w in pts.windows(2) {
        let seg = (w[1] - w[0]).length();
        if d <= seg {
            return w[0] + (w[1] - w[0]) * (d / seg.max(0.001));
        }
        d -= seg;
    }
    *pts.last().unwrap()
}

fn halo(p: &Painter, center: Pos2, rx: f32, ry: f32, alpha: f32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, theme::with_alpha(theme::BLUE, alpha));
    const N: u32 = 48;
    for i in 0..=N {
        let a = std::f32::consts::TAU * i as f32 / N as f32;
        mesh.colored_vertex(
            pos2(center.x + rx * a.cos(), center.y + ry * a.sin()),
            theme::with_alpha(theme::BLUE, 0.0),
        );
    }
    for i in 1..=N {
        mesh.add_triangle(0, i, i + 1);
    }
    p.add(Shape::mesh(mesh));
}

pub fn show(ui: &mut Ui, running: bool, labels: &Labels) {
    let width = ui.available_width().min(620.0);
    let s = width / W;
    let (rect, _) = ui.allocate_exact_size(vec2(width, H * s), eframe::egui::Sense::hover());
    let p = ui.painter().with_clip_rect(rect.expand(40.0));
    let t = ui.input(|i| i.time) as f32;
    let at = |x: f32, y: f32| pos2(rect.left() + x * s, rect.top() + y * s);

    if running {
        let breathe = 0.75 + 0.25 * (t * std::f32::consts::TAU / 6.0).sin();
        halo(&p, at(380.0, 115.0), 190.0 * s, 110.0 * s, 0.34 * breathe);
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    }

    // traces (left -> right) and their pulses
    let traces: [(Vec<Pos2>, bool); 3] = [
        (vec![at(178.0, 115.0), at(300.0, 115.0)], true),
        (vec![at(460.0, 98.0), at(494.0, 98.0), at(510.0, 82.0), at(548.0, 82.0)], true),
        (vec![at(460.0, 132.0), at(494.0, 132.0), at(510.0, 148.0), at(548.0, 148.0)], true),
    ];
    for (pts, active) in &traces {
        p.add(Shape::line(pts.clone(), Stroke::new(1.0, theme::edge(if *active { 0.18 } else { 0.05 }))));
        if running && *active {
            let len = length(pts);
            let n = 4;
            for i in 0..n {
                let d = ((t * 34.0 * s + i as f32 * len / n as f32) % len).max(0.0);
                let pos = point_at(pts, d);
                p.circle_filled(pos, 3.4, theme::with_alpha(theme::BLUE, 0.16));
                p.circle_filled(pos, 1.7, theme::BLUE);
            }
        }
    }

    let node = |x: f32, y: f32, w: f32, h: f32, label: &str, active: bool| {
        let r = Rect::from_min_size(at(x, y), vec2(w * s, h * s));
        art::module(&p, r, 10.0 * s, if active { 0.2 } else { 0.07 });
        let a = if active { 1.0 } else { 0.35 };
        p.circle_filled(pos2(r.left() + 18.0 * s, r.center().y), 3.0, theme::with_alpha(theme::BLUE, a));
        // Fit the label inside the box whatever the translation: shrink the font if needed.
        let avail = r.width() - 32.0 * s - 12.0 * s;
        let mut size = (13.0 * s).max(11.0);
        let mut galley = p.layout_no_wrap(label.to_owned(), theme::body(size), theme::with_alpha(theme::QUOTE, a));
        if galley.size().x > avail {
            size = (size * avail / galley.size().x).max(8.0);
            galley = p.layout_no_wrap(label.to_owned(), theme::body(size), theme::with_alpha(theme::QUOTE, a));
        }
        p.galley(pos2(r.left() + 32.0 * s, r.center().y - galley.size().y / 2.0), galley, theme::QUOTE);
    };
    node(48.0, 93.0, 130.0, 44.0, labels.discord, true);
    node(548.0, 60.0, 172.0, 44.0, labels.mic, true);
    node(548.0, 126.0, 172.0, 44.0, labels.output, true);

    // central chip
    let chip = Rect::from_min_size(at(300.0, 68.0), vec2(160.0 * s, 94.0 * s));
    art::module(&p, chip, 16.0 * s, 0.5);
    p.rect_stroke(
        chip.shrink(6.0 * s),
        super::widgets::cr(11.0 * s),
        Stroke::new(1.0, theme::edge(0.1)),
        eframe::egui::StrokeKind::Inside,
    );
    p.text(at(380.0, 104.0), Align2::CENTER_CENTER, "Sonar", theme::heading_semi((15.0 * s).max(13.0)), theme::LIGHT);
    p.text(at(380.0, 126.0), Align2::CENTER_CENTER, labels.chip_state, theme::body((12.0 * s).max(11.0)), theme::MUTED);
    for (x, y, a) in [(318.0, 86.0, 0.7), (442.0, 86.0, 0.7), (318.0, 144.0, 0.4), (442.0, 144.0, 0.4)] {
        art::dot(&p, at(x, y), 2.5 * s, a);
    }
    for (x, y) in [(8.0, 8.0), (752.0, 8.0), (8.0, 222.0), (752.0, 222.0)] {
        p.circle_filled(at(x, y), 2.0, theme::with_alpha(theme::BLUE, 0.3));
    }
}
