#![windows_subsystem = "windows"]

mod audio;
mod autostart;
mod config;
mod daemon;
mod engine;
mod events;
mod i18n;
mod icons;
mod ipc;
mod single_instance;
mod ui;
mod update;

use ipc::client::Client;
use ipc::protocol::Cmd;

/// How the exe was asked to run.
enum Mode {
    /// No arguments (Start menu / double click): make sure the service runs, then show the window.
    Launcher,
    /// `--background` (autostart) / `--daemon`: tray service only.
    Daemon,
    /// `--ui`: window only (started by the service or the launcher).
    Ui,
    /// `--state`: print the service state as JSON (developer tool).
    State,
}

fn parse_args() -> Mode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |f: &str| args.iter().any(|a| a == f);
    if has("--background") || has("--daemon") {
        Mode::Daemon
    } else if has("--ui") {
        Mode::Ui
    } else if has("--state") {
        Mode::State
    } else {
        Mode::Launcher
    }
}

/// Starts the service if it is not reachable yet, waiting briefly for it to come up.
fn ensure_daemon() -> bool {
    if Client::connect().is_ok() {
        return true;
    }
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).arg("--daemon").spawn();
    }
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(150));
        if Client::connect().is_ok() {
            return true;
        }
    }
    false
}

fn print_state() {
    use std::io::Write;
    unsafe {
        let _ = windows::Win32::System::Console::AttachConsole(windows::Win32::System::Console::ATTACH_PARENT_PROCESS);
    }
    let Ok(mut out) = std::fs::OpenOptions::new().write(true).open("CONOUT$") else { return };
    let text = match Client::connect().and_then(|mut c| c.send(Cmd::State, 0)) {
        Ok(state) => serde_json::to_string_pretty(&state).unwrap_or_default(),
        Err(e) => format!("service not reachable: {e}"),
    };
    let _ = writeln!(out, "{text}");
}

fn main() {
    match parse_args() {
        Mode::Daemon => daemon::run(),
        Mode::State => print_state(),
        Mode::Ui => ui::run(),
        Mode::Launcher => {
            ensure_daemon();
            ui::run();
        }
    }
}
