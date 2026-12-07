use super::{mode_keys, MODES};
use crate::config::Lang;
use crate::ipc::protocol::Cmd;
use crate::ui::app::App;
use crate::ui::theme;
use crate::ui::widgets::{capsule, eyebrow, heading, mode_tile, panel_frame, toggle, Cap};
use crate::update::Stage;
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

        section(ui, &app.t("set_mode"));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for m in MODES {
                let title = app.t(mode_keys(m).0);
                if mode_tile(ui, vec2(196.0, 172.0), m, &title, None, None, cfg.mode == m).clicked() && cfg.mode != m {
                    app.send(Cmd::SetMode(m));
                }
            }
        });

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

        section(ui, &app.t("set_upd"));
        let upd = app.update();
        panel_frame().show(ui, |ui| {
            ui.set_width(COLUMN - 44.0);
            if row(ui, &app.t("upd_auto"), &app.t("upd_auto_d"), cfg.auto_update) {
                app.send(Cmd::SetAutoUpdate(!cfg.auto_update));
            }
            ui.add_space(14.0);
            ui.separator();
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                let status = upd.status.clone();
                match status {
                    Some(s) if s.stage == Stage::Ready => {
                        if capsule(ui, &app.tf("upd_install_v", &[("v", s.version)]), Cap::Primary).clicked() {
                            app.send(Cmd::InstallUpdate);
                        }
                    }
                    Some(s) => {
                        ui.label(
                            RichText::new(app.tf("upd_banner", &[("v", s.version)]))
                                .font(theme::body(14.0))
                                .color(theme::BODY),
                        );
                        ui.label(RichText::new(app.t("upd_downloading")).font(theme::body(13.0)).color(theme::MUTED));
                    }
                    None => {
                        if capsule(ui, &app.t(if upd.checking { "upd_checking" } else { "upd_check" }), Cap::Normal)
                            .clicked()
                            && !upd.checking
                        {
                            app.send(Cmd::CheckUpdate);
                        }
                        let note = match upd.last_result.as_deref() {
                            Some("uptodate") => Some("upd_uptodate"),
                            Some("error") => Some("upd_error"),
                            _ => None,
                        };
                        if let Some(key) = note.filter(|_| !upd.checking) {
                            ui.label(RichText::new(app.t(key)).font(theme::body(13.0)).color(theme::MUTED));
                        }
                    }
                }
            });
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
