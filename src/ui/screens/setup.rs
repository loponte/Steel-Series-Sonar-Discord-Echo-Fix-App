//! First-run wizard: language -> background -> done. (There is nothing to choose about
//! devices: Discord is always muted on the Sonar microphone and on the user's original output.)

use crate::config::Lang;
use crate::ipc::protocol::Cmd;
use crate::ui::app::{App, Screen};
use crate::ui::widgets::{
    capsule, centered_row, cr, eyebrow, glass_card, heading, paint_orb, panel_frame, paragraph, toggle, Cap,
};
use crate::ui::{art, theme};
use eframe::egui::{vec2, Align, Layout, RichText, Sense, Stroke, Ui};

fn steps(ui: &mut Ui, active: usize) {
    ui.add_space(34.0);
    centered_row(ui, 28.0 * 2.0 + 8.0, 8.0, |ui| {
        for i in 0..2 {
            let (rect, _) = ui.allocate_exact_size(vec2(28.0, 3.0), Sense::hover());
            let color = if i < active { theme::lerp(theme::BLUE, theme::GLINT, 0.5) } else { theme::WASH };
            ui.painter().rect_filled(rect, cr(2.0), color);
        }
    });
}

pub fn language(app: &mut App, ui: &mut Ui) {
    ui.add_space(24.0);
    eyebrow(ui, &app.t("s1_eyebrow"));
    ui.add_space(20.0);
    heading(ui, &app.t("s1_h"), 44.0);
    ui.add_space(36.0);
    let current = app.cfg().language;
    let mut pick = None;
    centered_row(ui, 330.0 * 2.0 + 24.0, 24.0, |ui| {
        for (lang, code, title, sub) in
            [(Lang::PtBr, "PT", "Português", app.t("s1_pt_sub")), (Lang::En, "EN", "English", app.t("s1_en_sub"))]
        {
            let r = glass_card(ui, vec2(330.0, 250.0), title, &sub, current == Some(lang), |p, area| {
                art::language_emblem(p, area, code)
            });
            if r.clicked() {
                pick = Some(lang);
            }
        }
    });
    if let Some(lang) = pick {
        app.send(Cmd::SetLanguage(lang));
        app.screen = Screen::Background;
    }
    steps(ui, 1);
}

pub fn background(app: &mut App, ui: &mut Ui) {
    ui.add_space(24.0);
    eyebrow(ui, &app.t("s3_eyebrow"));
    ui.add_space(20.0);
    heading(ui, &app.t("s3_h"), 44.0);
    ui.add_space(12.0);
    paragraph(ui, &app.t("s3_p"), 480.0, theme::BODY);
    ui.add_space(34.0);
    let autostart = app.cfg().autostart;
    let (title, desc) = (app.t("startup"), app.t("startup_d"));
    let mut flip = false;
    centered_row(ui, 520.0, 0.0, |ui| {
        panel_frame().show(ui, |ui| {
            ui.set_width(476.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(&title).font(theme::body(15.0)).color(theme::QUOTE));
                    ui.label(RichText::new(&desc).font(theme::body(13.0)).color(theme::MUTED));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    flip = toggle(ui, autostart).clicked();
                });
            });
        });
    });
    if flip {
        app.send(Cmd::SetAutostart(!autostart));
    }
    ui.add_space(26.0);
    let (back, finish) = (app.t("back"), app.t("finish"));
    centered_row(ui, 230.0, 12.0, |ui| {
        if capsule(ui, &back, Cap::Normal).clicked() {
            app.screen = Screen::Language;
        }
        if capsule(ui, &finish, Cap::Primary).clicked() {
            app.send(Cmd::CompleteSetup);
            app.screen = Screen::Done;
            app.done_at = Some(ui.input(|i| i.time));
        }
    });
    steps(ui, 2);
}

pub fn done(app: &mut App, ui: &mut Ui) {
    ui.add_space(24.0);
    eyebrow(ui, &app.t("s4_eyebrow"));
    ui.add_space(20.0);
    heading(ui, &app.t("s4_h"), 44.0);
    ui.add_space(12.0);
    paragraph(ui, &app.t("s4_p"), 460.0, theme::BODY);
    ui.add_space(34.0);
    let (rect, _) = ui.allocate_exact_size(vec2(120.0, 120.0), Sense::hover());
    let t = ui.input(|i| i.time) as f32;
    let pulse = (t / 2.4).fract();
    ui.painter().circle_stroke(
        rect.center(),
        46.0 + 12.0 * pulse,
        Stroke::new(1.0, theme::with_alpha(theme::BLUE, 0.35 * (1.0 - pulse))),
    );
    paint_orb(ui.painter(), rect.center(), 92.0, true);
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    if let Some(start) = app.done_at {
        if ui.input(|i| i.time) - start > 3.2 {
            ui.ctx().send_viewport_cmd(eframe::egui::ViewportCommand::Close);
        }
    }
}
