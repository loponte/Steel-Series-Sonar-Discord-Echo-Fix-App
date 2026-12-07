//! Background protection loop: keeps Discord muted on the protected outputs.

use crate::audio::{self, ComGuard, Pass};
use crate::events::{EventLog, Sink};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

const INTERVAL: Duration = Duration::from_secs(1);

pub struct Engine {
    muted: Arc<AtomicUsize>,
    devices: Arc<AtomicUsize>,
    running: Arc<AtomicBool>,
    stop_tx: Option<Sender<()>>,
    handle: Option<JoinHandle<()>>,
    log: Arc<EventLog>,
    on_change: Arc<dyn Fn() + Send + Sync>,
}

impl Engine {
    pub fn new(log: Arc<EventLog>, on_change: Arc<dyn Fn() + Send + Sync>) -> Self {
        Self {
            muted: Arc::new(AtomicUsize::new(0)),
            devices: Arc::new(AtomicUsize::new(0)),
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

    /// Discord sessions currently muted.
    pub fn muted(&self) -> usize {
        self.muted.load(Ordering::Relaxed)
    }

    /// Protected endpoints found on the last pass.
    pub fn devices(&self) -> usize {
        self.devices.load(Ordering::Relaxed)
    }

    pub fn start(&mut self) {
        if self.is_running() {
            return;
        }
        self.running.store(true, Ordering::Relaxed);
        self.muted.store(0, Ordering::Relaxed);
        let (tx, rx) = mpsc::channel::<()>();
        self.stop_tx = Some(tx);

        let (muted, devices, log, on_change) =
            (self.muted.clone(), self.devices.clone(), self.log.clone(), self.on_change.clone());
        self.handle = Some(std::thread::spawn(move || {
            let _com = ComGuard::new();
            audio::release_sonar_outputs();
            loop {
                let Pass { devices: d, sessions: n } = audio::protect(true);
                let changed_devices = d != devices.swap(d, Ordering::Relaxed);
                let changed_sessions = n != muted.swap(n, Ordering::Relaxed);
                if changed_sessions {
                    log.emit(if n > 0 { "log_muted" } else { "log_waiting" }, &[("n", n.to_string())]);
                }
                if changed_devices || changed_sessions {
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
            audio::unprotect();
        }
        self.muted.store(0, Ordering::Relaxed);
        if !quiet {
            self.log.emit("log_stopped", &[]);
        }
        (self.on_change)();
    }
}
