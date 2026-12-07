//! The tray service: owns the protection engine, the settings and the tray icon, and
//! serves the window over IPC. Lightweight on purpose: it never loads the GUI stack.

mod memory;
mod tray;

use crate::config::{Config, Lang};
use crate::engine::Engine;
use crate::events::{EventLog, Sink};
use crate::ipc::protocol::{Cmd, OutputState, State};
use crate::ipc::server::{self, Handler};
use crate::{audio, autostart, single_instance};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_APP};

pub const MSG_REFRESH: u32 = WM_APP + 1;
pub const MSG_QUIT: u32 = WM_APP + 2;

const OUTPUTS_TTL: Duration = Duration::from_secs(2);

/// State shared by the tray thread and the IPC threads.
pub struct Ctx {
    config: Mutex<Config>,
    engine: Mutex<Engine>,
    log: Arc<EventLog>,
    main_thread: u32,
    /// Available outputs, refreshed at most every few seconds (enumerating endpoints is not free).
    outputs_cache: Mutex<Option<(Instant, Vec<audio::OutputInfo>)>>,
}

impl Ctx {
    fn post(&self, msg: u32) {
        unsafe {
            let _ = PostThreadMessageW(self.main_thread, msg, Default::default(), Default::default());
        }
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

    fn available_outputs(&self) -> Vec<audio::OutputInfo> {
        let mut cache = self.outputs_cache.lock().unwrap();
        if let Some((at, list)) = cache.as_ref() {
            if at.elapsed() < OUTPUTS_TTL {
                return list.clone();
            }
        }
        let list = {
            let _com = audio::ComGuard::new();
            audio::list_outputs()
        };
        *cache = Some((Instant::now(), list.clone()));
        list
    }

    fn snapshot(&self, since: u64) -> State {
        let (events, last_seq) = self.log.since(since);
        let config = self.config.lock().unwrap().clone();
        let outputs = self
            .available_outputs()
            .into_iter()
            .map(|o| OutputState {
                selected: config.outputs.as_ref().is_none_or(|ids| ids.contains(&o.id)),
                id: o.id,
                name: o.name,
            })
            .collect();
        let engine = self.engine.lock().unwrap();
        State {
            config,
            outputs,
            running: engine.is_running(),
            muted: engine.muted(),
            devices: engine.devices(),
            version: env!("CARGO_PKG_VERSION").to_string(),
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
            Cmd::SetAutostart(on) => {
                self.update_config(|c| c.autostart = on);
                autostart::set(on);
            }
            Cmd::SetProtection(on) => self.set_protection(on),
            Cmd::SetOutputs(outputs) => {
                self.update_config(|c| c.outputs = outputs.clone());
                self.engine.lock().unwrap().set_outputs(outputs);
            }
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
                let (log, outputs) = (self.log.clone(), self.config.lock().unwrap().outputs.clone());
                log.emit("diag_start", &[]);
                std::thread::spawn(move || audio::diagnose(&*log, &outputs));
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
    let engine = Engine::new(config.outputs.clone(), log.clone(), notify);
    let start = config.setup_done && config.protection;
    let ctx = Arc::new(Ctx {
        config: Mutex::new(config),
        engine: Mutex::new(engine),
        log,
        main_thread,
        outputs_cache: Mutex::new(None),
    });
    if start {
        ctx.engine.lock().unwrap().start();
    }

    if server::serve(ctx.clone()).is_err() {
        return;
    }
    memory::keep_trimmed();
    tray::run(ctx.clone());
    ctx.engine.lock().unwrap().stop(true);
}
