use crate::ipc::protocol::Cmd;
use crate::ui::app::App;
use crate::ui::schematic::{self, Labels};
use crate::ui::theme;
use crate::ui::widgets::{capsule, centered_row, eyebrow, heading, paragraph, stat_tile, Cap};
use eframe::egui::{RichText, Ui};

pub fn show(app: &mut App, ui: &mut Ui) {
    let (running, muted, cfg) = (app.running(), app.muted(), app.cfg());
    if let Some(status) = app.update().status {
        let ready = status.stage == crate::update::Stage::Ready;
        let text = app.tf("upd_banner", &[("v", status.version.clone())]);
        ui.add_space(4.0);
        centered_row(ui, 420.0, 12.0, |ui| {
            ui.label(RichText::new(text).font(theme::body(14.0)).color(theme::BODY));
            if ready {
                if capsule(ui, &app.t("upd_install"), Cap::Primary).clicked() {
                    app.send(Cmd::InstallUpdate);
                }
            } else {
                ui.label(RichText::new(app.t("upd_downloading")).font(theme::body(13.0)).color(theme::MUTED));
            }
        });
    }
    ui.add_space(8.0);
    eyebrow(ui, &app.t(if running { "e_on" } else { "e_off" }));
    ui.add_space(14.0);
    heading(ui, &app.t(if running { "h_on" } else { "h_off" }), 40.0);
    ui.add_space(8.0);
    let sub = if !running {
        app.t("p_off")
    } else if muted == 0 {
        app.t("p_wait")
    } else if muted == 1 {
        app.t("p_n1")
    } else {
        app.tf("p_n", &[("n", muted.to_string())])
    };
    paragraph(ui, &sub, 460.0, theme::BODY);
    ui.add_space(10.0);

    let labels = Labels {
        discord: "Discord",
        chip_state: &app.t(if running { "chip_on" } else { "chip_off" }),
        mic: &app.t("n_mic"),
        headset: &app.t("n_hs"),
    };
    schematic::show(ui, cfg.mode, running, &labels);

    ui.add_space(8.0);
    let mode_name = app.t(super::mode_keys(cfg.mode).0);
    let yes_no = app.t(if cfg.autostart { "yes" } else { "no" });
    centered_row(ui, 216.0 * 3.0 + 16.0, 8.0, |ui| {
        stat_tile(ui, &app.t("st_sessions"), &muted.to_string());
        stat_tile(ui, &app.t("st_devices"), &mode_name);
        stat_tile(ui, &app.t("st_startup"), &yes_no);
    });

    ui.add_space(22.0);
    let (toggle_label, diag_label) = (app.t(if running { "pause" } else { "resume" }), app.t("diag"));
    centered_row(ui, 360.0, 12.0, |ui| {
        if capsule(ui, &toggle_label, Cap::Primary).clicked() {
            app.send(Cmd::SetProtection(!running));
        }
        if capsule(ui, &diag_label, Cap::Normal).clicked() {
            app.send(Cmd::Diagnose);
            app.screen = crate::ui::app::Screen::Activity;
        }
    });
}
