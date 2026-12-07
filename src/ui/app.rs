//! The window: screen routing, header, navigation, and access to the service state.

use super::backend::Backend;
use super::screens::{activity, dashboard, settings, setup};
use super::widgets::{centered_row, nav_item, paint_orb};
use super::{background, theme};
use crate::config::{Config, Lang};
use crate::events::Event;
use crate::i18n;
use crate::ipc::protocol::{Cmd, State};
use eframe::egui::{self, pos2, vec2, Align2, Rect, ScrollArea, Ui, UiBuilder};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Language,
    Background,
    Done,
    Dashboard,
    Activity,
    Settings,
}

pub struct App {
    backend: Backend,
    state: Option<State>,
    pub screen: Screen,
    /// Time (egui clock) when the "all set" screen appeared; the window closes shortly after.
    pub done_at: Option<f64>,
    routed: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        super::theme::install(&cc.egui_ctx);
        Self {
            backend: Backend::spawn(cc.egui_ctx.clone()),
            state: None,
            screen: Screen::Language,
            done_at: None,
            routed: false,
        }
    }

    // ── service state ──
    pub fn cfg(&self) -> Config {
        self.state.as_ref().map(|s| s.config.clone()).unwrap_or_default()
    }
    pub fn running(&self) -> bool {
        self.state.as_ref().is_some_and(|s| s.running)
    }
    pub fn muted(&self) -> usize {
        self.state.as_ref().map_or(0, |s| s.muted)
    }
    pub fn outputs(&self) -> Vec<crate::ipc::protocol::OutputState> {
        self.state.as_ref().map(|s| s.outputs.clone()).unwrap_or_default()
    }
    pub fn devices(&self) -> usize {
        self.state.as_ref().map_or(0, |s| s.devices)
    }
    pub fn version(&self) -> String {
        self.state.as_ref().map(|s| s.version.clone()).unwrap_or_default()
    }
    pub fn logs(&self) -> Vec<Event> {
        self.backend.logs()
    }
    pub fn send(&self, cmd: Cmd) {
        self.backend.send(cmd);
    }

    // ── translations ──
    pub fn lang(&self) -> Lang {
        self.cfg().language.unwrap_or_else(i18n::system_default)
    }
    pub fn t(&self, key: &str) -> String {
        i18n::t(self.lang(), key)
    }
    pub fn tf(&self, key: &str, params: &[(&str, String)]) -> String {
        let owned: Vec<(String, String)> = params.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
        i18n::tf(self.lang(), key, &owned)
    }

    fn header(&self, ui: &mut Ui, rect: Rect) {
        let p = ui.painter();
        let text = "Sonar Discord Fix";
        let galley = p.layout_no_wrap(text.to_owned(), theme::medium(14.0), theme::QUOTE);
        let total = 22.0 + 10.0 + galley.size().x;
        let x = rect.center().x - total / 2.0;
        paint_orb(p, pos2(x + 11.0, rect.top() + 26.0), 22.0, self.running());
        p.galley(pos2(x + 32.0, rect.top() + 26.0 - galley.size().y / 2.0), galley, theme::QUOTE);
    }

    fn nav(&mut self, ui: &mut Ui) {
        let items = [(Screen::Dashboard, "nav_main"), (Screen::Activity, "nav_log"), (Screen::Settings, "nav_set")];
        let labels: Vec<String> = items.iter().map(|(_, k)| self.t(k)).collect();
        let total = 3.0 * 32.0 + labels.len() as f32 * 60.0;
        ui.add_space(0.0);
        centered_row(ui, total, 4.0, |ui| {
            for ((screen, _), label) in items.iter().zip(&labels) {
                if nav_item(ui, label, self.screen == *screen).clicked() {
                    self.screen = *screen;
                }
            }
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let rect = ui.max_rect();
        background::paint(ui.painter(), rect);

        self.state = self.backend.state();
        if self.backend.service_gone() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        let Some(state) = &self.state else {
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                i18n::t(i18n::system_default(), "connecting"),
                theme::body(15.0),
                theme::MUTED,
            );
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(120));
            return;
        };
        if !self.routed {
            self.routed = true;
            self.screen = if state.config.setup_done { Screen::Dashboard } else { Screen::Language };
        }

        self.header(ui, rect);
        let in_app = matches!(self.screen, Screen::Dashboard | Screen::Activity | Screen::Settings);
        if in_app {
            let nav_rect = Rect::from_min_size(pos2(rect.left(), rect.top() + 52.0), vec2(rect.width(), 36.0));
            ui.scope_builder(UiBuilder::new().max_rect(nav_rect), |ui| self.nav(ui));
        }

        let top = rect.top() + if in_app { 100.0 } else { 64.0 };
        let width = (rect.width() - 32.0).min(900.0);
        let body = Rect::from_min_max(
            pos2(rect.center().x - width / 2.0, top),
            pos2(rect.center().x + width / 2.0, rect.bottom()),
        );
        ui.scope_builder(UiBuilder::new().max_rect(body), |ui| {
            ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.vertical_centered(|ui| match self.screen {
                    Screen::Language => setup::language(self, ui),
                    Screen::Background => setup::background(self, ui),
                    Screen::Done => setup::done(self, ui),
                    Screen::Dashboard => dashboard::show(self, ui),
                    Screen::Activity => activity::show(self, ui),
                    Screen::Settings => settings::show(self, ui),
                });
            });
        });
    }
}
