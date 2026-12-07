//! Tray icon + menu and the Win32 message loop of the daemon's main thread.

use super::{Ctx, MSG_QUIT, MSG_REFRESH};
use crate::{i18n, icons};
use std::sync::Arc;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, TranslateMessage, MSG};

const ICON_SIZE: u32 = 64;

/// Opens (or focuses) the window by launching ourselves in UI mode.
pub fn open_window() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).arg("--ui").spawn();
    }
}

struct Items {
    open: MenuItem,
    toggle: MenuItem,
    update: MenuItem,
    quit: MenuItem,
}

fn texts(ctx: &Ctx, items: &Items, tray: &TrayIcon) {
    let lang = ctx.language();
    let running = ctx.running();
    items.open.set_text(i18n::t(lang, "tray_open"));
    items.toggle.set_text(i18n::t(lang, if running { "tray_pause" } else { "tray_resume" }));
    items.quit.set_text(i18n::t(lang, "tray_quit"));
    let ready = ctx.update_info().status.filter(|s| s.stage == crate::update::Stage::Ready);
    items.update.set_text(match ready {
        Some(s) => i18n::tf(lang, "tray_update", &[("v".to_string(), s.version)]),
        None => i18n::t(lang, "tray_check"),
    });
    let state = i18n::t(lang, if running { "tray_on" } else { "tray_off" });
    let _ = tray.set_tooltip(Some(format!("Sonar Discord Fix — {state}")));
    let rgba = icons::render(running, ICON_SIZE);
    if let Ok(icon) = Icon::from_rgba(rgba, ICON_SIZE, ICON_SIZE) {
        let _ = tray.set_icon(Some(icon));
    }
}

pub fn run(ctx: Arc<Ctx>) {
    let items = Items {
        open: MenuItem::with_id("open", "Open", true, None),
        toggle: MenuItem::with_id("toggle", "Pause", true, None),
        update: MenuItem::with_id("update", "Check for updates", true, None),
        quit: MenuItem::with_id("quit", "Quit", true, None),
    };
    let menu = Menu::new();
    let _ =
        menu.append_items(&[&items.open, &items.toggle, &items.update, &PredefinedMenuItem::separator(), &items.quit]);

    let icon = Icon::from_rgba(icons::render(ctx.running(), ICON_SIZE), ICON_SIZE, ICON_SIZE).expect("tray icon");
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_icon(icon)
        .with_tooltip("Sonar Discord Fix")
        .build()
        .expect("tray icon");

    let on_menu = ctx.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| match e.id.0.as_str() {
        "open" => open_window(),
        "toggle" => on_menu.toggle_protection(),
        "update" => {
            if on_menu.update_info().status.is_some_and(|s| s.stage == crate::update::Stage::Ready) {
                on_menu.install_update();
            } else {
                on_menu.check_update();
            }
        }
        "quit" => on_menu.quit(),
        _ => {}
    })));
    TrayIconEvent::set_event_handler(Some(|e: TrayIconEvent| {
        if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
            open_window();
        }
    }));

    texts(&ctx, &items, &tray);

    let mut msg = MSG::default();
    unsafe {
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            match msg.message {
                MSG_REFRESH => texts(&ctx, &items, &tray),
                MSG_QUIT => break,
                _ => {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }
    }
}
