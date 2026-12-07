use crate::ipc::protocol::Cmd;
use crate::ui::app::{App, Screen};
use crate::ui::schematic::{self, Labels};
use crate::ui::theme;
use crate::ui::widgets::{capsule, centered_row, eyebrow, heading, paragraph, stat_tile, Cap};
use eframe::egui::Ui;

pub fn show(app: &mut App, ui: &mut Ui) {
    let (running, muted, devices, cfg) = (app.running(), app.muted(), app.devices(), app.cfg());
    ui.add_space(8.0);
    eyebrow(ui, &app.t(if running { "e_on" } else { "e_off" }));
    ui.add_space(14.0);
    heading(ui, &app.t(if running { "h_on" } else { "h_off" }), 40.0);
    ui.add_space(8.0);
    let sub = if !running {
        app.t("p_off")
    } else if devices == 0 {
        app.t("p_nodev")
    } else if muted == 0 {
        app.t("p_wait")
    } else if muted == 1 {
        app.t("p_n1")
    } else {
        app.tf("p_n", &[("n", muted.to_string())])
    };
    paragraph(ui, &sub, 480.0, theme::BODY);
    ui.add_space(10.0);

    let labels = Labels {
        discord: "Discord",
        chip_state: &app.t(if running { "chip_on" } else { "chip_off" }),
        mic: &app.t("n_mic"),
        output: &app.t("n_out"),
    };
    schematic::show(ui, running, &labels);

    ui.add_space(8.0);
    let yes_no = app.t(if cfg.autostart { "yes" } else { "no" });
    centered_row(ui, 216.0 * 3.0 + 16.0, 8.0, |ui| {
        stat_tile(ui, &app.t("st_sessions"), &muted.to_string());
        stat_tile(ui, &app.t("st_devices"), &devices.to_string());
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
            app.screen = Screen::Activity;
        }
    });
}
