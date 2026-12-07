//! Background protection loop: keeps Discord muted on the selected devices.

use crate::audio::{self, ComGuard};
use crate::config::Mode;
use crate::events::{EventLog, Sink};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

const INTERVAL: Duration = Duration::from_secs(1);

pub struct Engine {
    mode: Arc<Mutex<Mode>>,
    muted: Arc<AtomicUsize>,
    running: Arc<AtomicBool>,
    stop_tx: Option<Sender<()>>,
    handle: Option<JoinHandle<()>>,
    log: Arc<EventLog>,
    on_change: Arc<dyn Fn() + Send + Sync>,
}

impl Engine {
    pub fn new(mode: Mode, log: Arc<EventLog>, on_change: Arc<dyn Fn() + Send + Sync>) -> Self {
        Self {
            mode: Arc::new(Mutex::new(mode)),
            muted: Arc::new(AtomicUsize::new(0)),
            running: Arc::new(AtomicBool::new(false)),
            stop_tx: None,
            handle: None,
            log,
            on_change,
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    pub fn muted(&self) -> usize {
        self.muted.load(Ordering::Relaxed)
    }

    /// Changes the mode; devices that left the selection are released right away.
    pub fn set_mode(&self, mode: Mode) {
        *self.mode.lock().unwrap() = mode;
        if self.is_running() {
            let _com = ComGuard::new();
            audio::unmute_all();
        }
    }

    pub fn start(&mut self) {
        if self.is_running() {
            return;
        }
        self.running.store(true, Ordering::Relaxed);
        self.muted.store(0, Ordering::Relaxed);
        let (tx, rx) = mpsc::channel::<()>();
        self.stop_tx = Some(tx);

        let (mode, muted, log, on_change) =
            (self.mode.clone(), self.muted.clone(), self.log.clone(), self.on_change.clone());
        self.handle = Some(std::thread::spawn(move || {
            let _com = ComGuard::new();
            let mut last_mode = None;
            loop {
                let current = *mode.lock().unwrap();
                if last_mode != Some(current) {
                    // A mute lives as long as the audio session: give Discord its sound back on
                    // devices this mode leaves alone (changed mode, or muted by an earlier version).
                    audio::release_untargeted(current);
                    last_mode = Some(current);
                }
                let n = audio::set_discord_muted(current, true);
                if n != muted.swap(n, Ordering::Relaxed) {
                    log.emit(if n > 0 { "log_muted" } else { "log_waiting" }, &[("n", n.to_string())]);
                    on_change();
                }
                match rx.recv_timeout(INTERVAL) {
                    Err(RecvTimeoutError::Timeout) => {}
                    _ => break,
                }
            }
        }));
        self.log.emit("log_started", &[]);
        (self.on_change)();
    }

    pub fn stop(&mut self, quiet: bool) {
        if !self.is_running() {
            return;
        }
        self.running.store(false, Ordering::Relaxed);
        drop(self.stop_tx.take());
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
        {
            let _com = ComGuard::new();
            audio::unmute_all();
        }
        self.muted.store(0, Ordering::Relaxed);
        if !quiet {
            self.log.emit("log_stopped", &[]);
        }
        (self.on_change)();
    }
}
