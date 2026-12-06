//! Event log shared between the engine/diagnostics (producers) and the UI (via IPC).
//! Events carry a translation key + parameters; the UI translates them.

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::Mutex;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub seq: u64,
    /// "HH:MM:SS" local time.
    pub time: String,
    /// Locale key, or `"raw"` (then `params` has a single `text` entry).
    pub key: String,
    pub params: Vec<(String, String)>,
}

/// Anything that can receive events (the log, or a test collector).
pub trait Sink {
    fn emit(&self, key: &str, params: &[(&str, String)]);
}

const MAX_EVENTS: usize = 400;

#[derive(Default)]
pub struct EventLog {
    inner: Mutex<(u64, VecDeque<Event>)>,
}

impl EventLog {
    /// Events with `seq > since`, and the latest sequence number.
    pub fn since(&self, since: u64) -> (Vec<Event>, u64) {
        let g = self.inner.lock().unwrap();
        (g.1.iter().filter(|e| e.seq > since).cloned().collect(), g.0)
    }
}

impl Sink for EventLog {
    fn emit(&self, key: &str, params: &[(&str, String)]) {
        let mut g = self.inner.lock().unwrap();
        g.0 += 1;
        let ev = Event {
            seq: g.0,
            time: now_hms(),
            key: key.to_string(),
            params: params.iter().map(|(k, v)| (k.to_string(), v.clone())).collect(),
        };
        g.1.push_back(ev);
        while g.1.len() > MAX_EVENTS {
            g.1.pop_front();
        }
    }
}

fn now_hms() -> String {
    use windows::Win32::System::SystemInformation::GetLocalTime;
    let t = unsafe { GetLocalTime() };
    format!("{:02}:{:02}:{:02}", t.wHour, t.wMinute, t.wSecond)
}
