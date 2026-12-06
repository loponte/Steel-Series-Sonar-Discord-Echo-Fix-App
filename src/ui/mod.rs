//! The window (egui). It is a thin client of the tray service: no audio or settings logic.

mod app;
mod art;
mod backend;
mod background;
mod schematic;
mod screens;
mod theme;
mod widgets;

use crate::config::Config;
use crate::{icons, single_instance};
use eframe::egui::{IconData, ViewportBuilder};
use std::sync::Arc;
use windows::core::w;
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE};

const TITLE: &str = "Sonar Discord Fix";

/// Brings the already-open window forward.
fn focus_existing() {
    unsafe {
        if let Ok(hwnd) = FindWindowW(None, w!("Sonar Discord Fix")) {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

pub fn run() {
    let Some(_instance) = single_instance::acquire("Local\\SonarDiscordFix.UI") else {
        focus_existing();
        return;
    };
    let theme = Config::load().icon;
    let icon = IconData { rgba: icons::render(theme, true, 64), width: 64, height: 64 };
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title(TITLE)
            .with_inner_size([1000.0, 760.0])
            .with_min_inner_size([880.0, 640.0])
            .with_icon(Arc::new(icon)),
        ..Default::default()
    };
    let _ = eframe::run_native(TITLE, options, Box::new(|cc| Ok(Box::new(app::App::new(cc)))));
}
