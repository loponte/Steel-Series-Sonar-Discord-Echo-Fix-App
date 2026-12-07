//! Talks to the tray service on a worker thread: polls the state twice a second, sends
//! commands, and wakes the UI only when something changed.

use crate::ipc::client::Client;
use crate::ipc::protocol::{Cmd, State};
use eframe::egui;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::events::Event;

const POLL: Duration = Duration::from_millis(500);
/// Consecutive failed requests (about 5 s) before we consider the service gone.
const MAX_FAILS: u32 = 10;

#[derive(Default)]
struct Shared {
    state: Mutex<Option<State>>,
    logs: Mutex<Vec<Event>>,
    gone: AtomicBool,
}

pub struct Backend {
    tx: Sender<Cmd>,
    shared: Arc<Shared>,
}

impl Backend {
    pub fn spawn(ctx: egui::Context) -> Self {
        let (tx, rx) = mpsc::channel::<Cmd>();
        let shared = Arc::new(Shared::default());
        let worker = shared.clone();
        std::thread::spawn(move || {
            let (mut client, mut since, mut fails) = (None::<Client>, 0u64, 0u32);
            loop {
                let cmd = match rx.recv_timeout(POLL) {
                    Ok(c) => c,
                    Err(RecvTimeoutError::Timeout) => Cmd::State,
                    Err(RecvTimeoutError::Disconnected) => break,
                };
                if client.is_none() {
                    client = Client::connect().ok();
                }
                match client.as_mut().map(|c| c.send(cmd, since)) {
                    Some(Ok(state)) => {
                        fails = 0;
                        since = state.last_seq;
                        let mut changed = !state.events.is_empty();
                        worker.logs.lock().unwrap().extend(state.events.iter().cloned());
                        let mut slot = worker.state.lock().unwrap();
                        let differs = slot.as_ref().is_none_or(|old| {
                            old.config != state.config
                                || old.running != state.running
                                || old.muted != state.muted
                                || old.devices != state.devices
                                || old.outputs != state.outputs
                        });
                        changed |= differs;
                        *slot = Some(State { events: Vec::new(), ..state });
                        drop(slot);
                        if changed {
                            ctx.request_repaint();
                        }
                    }
                    _ => {
                        client = None;
                        fails += 1;
                        if fails >= MAX_FAILS {
                            worker.gone.store(true, Ordering::Relaxed);
                            ctx.request_repaint();
                        }
                    }
                }
            }
        });
        Self { tx, shared }
    }

    pub fn send(&self, cmd: Cmd) {
        let _ = self.tx.send(cmd);
    }

    pub fn state(&self) -> Option<State> {
        self.shared.state.lock().unwrap().clone()
    }

    pub fn logs(&self) -> Vec<Event> {
        self.shared.logs.lock().unwrap().clone()
    }

    /// The service stopped answering (e.g. the user quit it from the tray).
    pub fn service_gone(&self) -> bool {
        self.shared.gone.load(Ordering::Relaxed)
    }
}
