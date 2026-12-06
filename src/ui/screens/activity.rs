use crate::ui::app::App;
use crate::ui::theme;
use crate::ui::widgets::{cr, eyebrow, heading};
use eframe::egui::{vec2, Align2, RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui};

pub fn show(app: &mut App, ui: &mut Ui) {
    ui.add_space(8.0);
    eyebrow(ui, &app.t("log_eyebrow"));
    ui.add_space(16.0);
    heading(ui, &app.t("log_h"), 34.0);
    ui.add_space(26.0);

    let width = ui.available_width().min(820.0);
    ui.allocate_ui(vec2(width, 380.0), |ui| {
        ui.set_width(width);
        // title strip with three dim dots
        let (strip, _) = ui.allocate_exact_size(vec2(width, 36.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(strip, cr(12.0), theme::edge(0.02));
        p.rect_stroke(
            strip.union(strip.translate(vec2(0.0, 340.0))),
            cr(12.0),
            Stroke::new(1.0, theme::edge(0.07)),
            StrokeKind::Inside,
        );
        for i in 0..3 {
            p.circle_filled(strip.left_center() + vec2(18.0 + i as f32 * 15.0, 0.0), 4.5, theme::edge(0.16));
        }
        p.text(
            strip.left_center() + vec2(70.0, 0.0),
            Align2::LEFT_CENTER,
            app.t("log_title"),
            theme::body(13.0),
            theme::MUTED,
        );

        let logs = app.logs();
        let lang = app.lang();
        ui.add_space(8.0);
        ScrollArea::vertical().max_height(330.0).auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
            ui.set_width(width - 36.0);
            ui.add_space(4.0);
            if logs.is_empty() {
                ui.horizontal(|ui| {
                    ui.add_space(18.0);
                    ui.label(RichText::new(app.t("log_empty")).font(theme::body(12.5)).color(theme::MUTED));
                });
            }
            for ev in &logs {
                ui.horizontal(|ui| {
                    ui.add_space(18.0);
                    if ev.key == "raw" {
                        let text = ev.params.first().map(|(_, v)| v.as_str()).unwrap_or("");
                        ui.label(RichText::new(text).font(theme::body(12.5)).color(theme::MUTED));
                    } else {
                        let color =
                            if ev.key.contains("error") || ev.key.contains("fail") || ev.key.starts_with("diag_no") {
                                theme::BAD
                            } else if ev.key.contains("muted") || ev.key.contains("started") {
                                theme::BLUE
                            } else {
                                theme::BODY
                            };
                        ui.label(RichText::new(&ev.time).font(theme::body(12.5)).color(theme::MUTED));
                        ui.label(
                            RichText::new(crate::i18n::tf(lang, &ev.key, &ev.params))
                                .font(theme::body(12.5))
                                .color(color),
                        );
                    }
                });
            }
        });
    });
}
