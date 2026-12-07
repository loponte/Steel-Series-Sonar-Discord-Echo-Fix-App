//! The tray service: owns the protection engine, the settings and the tray icon, and
//! serves the window over IPC. Lightweight on purpose: it never loads the GUI stack.

mod memory;
mod tray;

use crate::config::{Config, Lang, Mode};
use crate::engine::Engine;
use crate::events::{EventLog, Sink};
use crate::ipc::protocol::{Cmd, State};
use crate::ipc::server::{self, Handler};
use crate::update::{UpdateInfo, Updater};
use crate::{audio, autostart, single_instance};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_APP};

pub const MSG_REFRESH: u32 = WM_APP + 1;
pub const MSG_QUIT: u32 = WM_APP + 2;

/// State shared by the tray thread and the IPC threads.
pub struct Ctx {
    config: Mutex<Config>,
    engine: Mutex<Engine>,
    log: Arc<EventLog>,
    updater: Arc<Updater>,
    main_thread: u32,
}

impl Ctx {
    fn post(&self, msg: u32) {
        unsafe {
            let _ = PostThreadMessageW(self.main_thread, msg, Default::default(), Default::default());
        }
    }

    pub fn config(&self) -> Config {
        self.config.lock().unwrap().clone()
    }

    pub fn running(&self) -> bool {
        self.engine.lock().unwrap().is_running()
    }

    pub fn language(&self) -> Lang {
        self.config.lock().unwrap().language.unwrap_or_else(crate::i18n::system_default)
    }

    pub fn set_protection(&self, on: bool) {
        let mut cfg = self.config.lock().unwrap();
        cfg.protection = on;
        cfg.save();
        let mut engine = self.engine.lock().unwrap();
        if on {
            engine.start();
        } else {
            engine.stop(false);
        }
    }

    pub fn toggle_protection(&self) {
        let on = !self.running();
        self.set_protection(on);
    }

    pub fn quit(&self) {
        self.post(MSG_QUIT);
    }

    pub fn update_info(&self) -> UpdateInfo {
        self.updater.info()
    }

    /// Looks for a newer release in the background and refreshes the UI when done.
    pub fn check_update(&self) {
        let (updater, thread) = (self.updater.clone(), self.main_thread);
        std::thread::spawn(move || {
            updater.refresh();
            unsafe {
                let _ = PostThreadMessageW(thread, MSG_REFRESH, Default::default(), Default::default());
            }
        });
    }

    /// Runs the downloaded installer and quits so it can replace this exe.
    pub fn install_update(&self) {
        if self.updater.apply() {
            self.quit();
        }
    }

    fn snapshot(&self, since: u64) -> State {
        let (events, last_seq) = self.log.since(since);
        let engine = self.engine.lock().unwrap();
        State {
            config: self.config.lock().unwrap().clone(),
            running: engine.is_running(),
            muted: engine.muted(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            update: self.updater.info(),
            events,
            last_seq,
        }
    }

    fn update_config(&self, f: impl FnOnce(&mut Config)) {
        let mut cfg = self.config.lock().unwrap();
        f(&mut cfg);
        cfg.save();
    }
}

impl Handler for Ctx {
    fn handle(&self, cmd: Cmd, since: u64) -> State {
        match cmd {
            Cmd::State => {}
            Cmd::SetLanguage(lang) => self.update_config(|c| c.language = Some(lang)),
            Cmd::SetMode(mode) => {
                self.update_config(|c| c.mode = mode);
                self.engine.lock().unwrap().set_mode(mode);
            }
            Cmd::SetAutostart(on) => {
                self.update_config(|c| c.autostart = on);
                autostart::set(on);
            }
            Cmd::SetProtection(on) => self.set_protection(on),
            Cmd::SetAutoUpdate(on) => self.update_config(|c| c.auto_update = on),
            Cmd::CheckUpdate => self.check_update(),
            Cmd::InstallUpdate => self.install_update(),
            Cmd::CompleteSetup => {
                let autostart_on = {
                    let mut cfg = self.config.lock().unwrap();
                    cfg.setup_done = true;
                    cfg.protection = true;
                    cfg.save();
                    cfg.autostart
                };
                autostart::set(autostart_on);
                self.set_protection(true);
            }
            Cmd::Diagnose => {
                let (log, mode): (Arc<EventLog>, Mode) = (self.log.clone(), self.config().mode);
                log.emit("diag_start", &[]);
                std::thread::spawn(move || audio::diagnose(&*log, mode));
            }
            Cmd::Quit => self.quit(),
        }
        self.post(MSG_REFRESH);
        self.snapshot(since)
    }
}

/// Runs the service until the user quits from the tray (or the window's Quit button).
pub fn run() {
    let Some(_instance) = single_instance::acquire("Local\\SonarDiscordFix.Daemon") else { return };

    let config = Config::load();
    if config.autostart {
        autostart::set(true); // keep the Run entry pointing at this exe (moved/reinstalled)
    }
    let log = Arc::new(EventLog::default());
    let main_thread = unsafe { GetCurrentThreadId() };

    // The engine notifies the tray thread through a posted message.
    let notify: Arc<dyn Fn() + Send + Sync> = Arc::new(move || unsafe {
        let _ = PostThreadMessageW(main_thread, MSG_REFRESH, Default::default(), Default::default());
    });
    let engine = Engine::new(config.mode, log.clone(), notify);
    let start = config.setup_done && config.protection;
    let updater = Arc::new(Updater::new(log.clone()));
    let ctx = Arc::new(Ctx { config: Mutex::new(config), engine: Mutex::new(engine), log, updater, main_thread });
    if start {
        ctx.engine.lock().unwrap().start();
    }

    if server::serve(ctx.clone()).is_err() {
        return;
    }
    memory::keep_trimmed();
    spawn_update_checks(ctx.clone());
    tray::run(ctx.clone());
    ctx.engine.lock().unwrap().stop(true);
}

/// First check shortly after start, then every few hours (only while the setting is on).
fn spawn_update_checks(ctx: Arc<Ctx>) {
    const FIRST: Duration = Duration::from_secs(30);
    const EVERY: Duration = Duration::from_secs(6 * 3600);
    // Installers downloaded by a previous version are no longer needed.
    let _ = std::fs::remove_dir_all(crate::config::data_dir().join("update"));
    std::thread::spawn(move || {
        std::thread::sleep(FIRST);
        loop {
            if ctx.config().auto_update {
                ctx.check_update();
            }
            std::thread::sleep(EVERY);
        }
    });
}
