use crate::config::Lang;
use crate::ipc::protocol::Cmd;
use crate::ui::app::App;
use crate::ui::theme;
use crate::ui::widgets::{capsule, eyebrow, heading, panel_frame, toggle, Cap};
use eframe::egui::{vec2, Align, Layout, RichText, Ui};

const COLUMN: f32 = 604.0;

fn section(ui: &mut Ui, text: &str) {
    ui.add_space(26.0);
    ui.label(RichText::new(text).font(theme::medium(12.0)).color(theme::MUTED));
    ui.add_space(8.0);
}

fn row(ui: &mut Ui, title: &str, desc: &str, value: bool) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(title).font(theme::body(15.0)).color(theme::QUOTE));
            ui.label(RichText::new(desc).font(theme::body(13.0)).color(theme::MUTED));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| clicked = toggle(ui, value).clicked());
    });
    clicked
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let cfg = app.cfg();
    let running = app.running();
    ui.add_space(8.0);
    eyebrow(ui, &app.t("set_eyebrow"));
    ui.add_space(16.0);
    heading(ui, &app.t("set_h"), 34.0);
    ui.add_space(4.0);

    ui.allocate_ui_with_layout(vec2(COLUMN, 0.0), Layout::top_down(Align::Min), |ui| {
        ui.set_width(COLUMN);

        section(ui, &app.t("set_lang"));
        ui.horizontal(|ui| {
            for (lang, label) in [(Lang::PtBr, "Português (Brasil)"), (Lang::En, "English")] {
                let style = if cfg.language == Some(lang) { Cap::Primary } else { Cap::Normal };
                if capsule(ui, label, style).clicked() {
                    app.send(Cmd::SetLanguage(lang));
                }
            }
        });

        section(ui, &app.t("set_out"));
        ui.label(RichText::new(app.t("set_out_d")).font(theme::body(13.0)).color(theme::MUTED));
        ui.add_space(10.0);
        let outputs = app.outputs();
        panel_frame().show(ui, |ui| {
            ui.set_width(COLUMN - 44.0);
            if outputs.is_empty() {
                ui.label(RichText::new(app.t("out_none")).font(theme::body(14.0)).color(theme::MUTED));
            }
            for (i, out) in outputs.iter().enumerate() {
                if i > 0 {
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(10.0);
                }
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&out.name).font(theme::body(15.0)).color(theme::QUOTE));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if toggle(ui, out.selected).clicked() {
                            let chosen: Vec<String> = outputs
                                .iter()
                                .filter(|o| if o.id == out.id { !o.selected } else { o.selected })
                                .map(|o| o.id.clone())
                                .collect();
                            app.send(Cmd::SetOutputs(Some(chosen)));
                        }
                    });
                });
            }
        });
        if cfg.outputs.is_some() {
            ui.add_space(12.0);
            if capsule(ui, &app.t("out_auto"), Cap::Normal).clicked() {
                app.send(Cmd::SetOutputs(None));
            }
        }

        section(ui, &app.t("set_sys"));
        panel_frame().show(ui, |ui| {
            ui.set_width(COLUMN - 44.0);
            if row(ui, &app.t("startup"), &app.t("startup_d"), cfg.autostart) {
                app.send(Cmd::SetAutostart(!cfg.autostart));
            }
            ui.add_space(14.0);
            ui.separator();
            ui.add_space(14.0);
            if row(ui, &app.t("prot"), &app.t("prot_d"), running) {
                app.send(Cmd::SetProtection(!running));
            }
        });

        ui.add_space(24.0);
        if capsule(ui, &app.t("quit"), Cap::Normal).clicked() {
            app.send(Cmd::Quit);
        }
        ui.add_space(18.0);
        ui.label(RichText::new(app.tf("ver", &[("v", app.version())])).font(theme::body(13.0)).color(theme::MUTED));
        ui.add_space(24.0);
    });
}
