//! Windows Core Audio (WASAPI): find the endpoints Discord must be muted on (see
//! [`matching`]) and mute Discord's audio sessions there.

mod devices;
mod matching;
mod processes;
mod sessions;

use crate::events::Sink;
pub use matching::Outputs;
use matching::Role;
use std::collections::HashSet;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

/// Initializes COM for the current thread (multithreaded apartment) until dropped.
pub struct ComGuard(bool);

impl ComGuard {
    pub fn new() -> Self {
        // S_OK / S_FALSE both require a matching CoUninitialize.
        Self(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

/// Result of one protection pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pass {
    /// Protected endpoints found right now (0 usually means Sonar is not running).
    pub devices: usize,
    /// Discord sessions muted/unmuted.
    pub sessions: usize,
}

/// An "original" output (a real speaker/headset, not a Sonar virtual device).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutputInfo {
    pub id: String,
    pub name: String,
}

fn discord_pids() -> HashSet<u32> {
    processes::discord_pids(&processes::snapshot())
}

/// The outputs the user can choose from. Requires COM on the calling thread.
pub fn list_outputs() -> Vec<OutputInfo> {
    devices::list_render()
        .map(|devs| {
            devs.into_iter()
                .filter(|d| matching::classify(&d.name) == Role::Original && !d.id.is_empty())
                .map(|d| OutputInfo { id: d.id, name: d.name })
                .collect()
        })
        .unwrap_or_default()
}

/// Mutes/unmutes Discord on every protected endpoint. Requires COM on the calling thread.
pub fn protect(mute: bool, outputs: &Outputs) -> Pass {
    let pids = discord_pids();
    let Ok(devs) = devices::list_render() else { return Pass::default() };
    let mut pass = Pass::default();
    for dev in devs.iter().filter(|d| matching::is_target(&d.name, &d.id, outputs)) {
        pass.devices += 1;
        if pids.is_empty() {
            continue;
        }
        let Ok(list) = sessions::list(&dev.raw) else { continue };
        for s in list.iter().filter(|s| pids.contains(&s.pid)) {
            if s.set_mute(mute) {
                pass.sessions += 1;
            }
        }
    }
    pass
}

/// Stops protecting: gives Discord its sound back everywhere we may have muted it.
pub fn unprotect() {
    protect(false, &None);
}

/// Gives Discord its sound back on every endpoint that is *not* protected right now: Sonar's
/// Chat/Gaming/Media/Aux outputs (earlier releases muted them) and original outputs the user
/// turned off. A mute lives as long as the session, so this must be done explicitly.
pub fn release_unprotected(outputs: &Outputs) {
    let pids = discord_pids();
    if pids.is_empty() {
        return;
    }
    let Ok(devs) = devices::list_render() else { return };
    for dev in devs.iter().filter(|d| !matching::is_target(&d.name, &d.id, outputs)) {
        let Ok(list) = sessions::list(&dev.raw) else { continue };
        for s in list.iter().filter(|s| pids.contains(&s.pid) && s.is_muted()) {
            s.set_mute(false);
        }
    }
}

/// Manual "detect and fix": lists the outputs and Discord's sessions, then runs one pass.
pub fn diagnose(sink: &dyn Sink, outputs: &Outputs) {
    let _com = ComGuard::new();
    let pids = discord_pids();
    if pids.is_empty() {
        sink.emit("diag_no_discord", &[]);
        return;
    }
    let mut sorted: Vec<_> = pids.iter().copied().collect();
    sorted.sort_unstable();
    sink.emit("diag_discord", &[("pids", sorted.iter().map(u32::to_string).collect::<Vec<_>>().join(", "))]);

    let Ok(devs) = devices::list_render() else {
        sink.emit("diag_enum_fail", &[]);
        return;
    };
    let targets = devs.iter().filter(|d| matching::is_target(&d.name, &d.id, outputs)).count();
    if targets == 0 {
        sink.emit("diag_no_devices", &[]);
        return;
    }
    sink.emit("diag_devices", &[("n", targets.to_string())]);

    for dev in &devs {
        let mark = if matching::is_target(&dev.name, &dev.id, outputs) { ">>" } else { "  " };
        sink.emit("raw", &[("text", format!("{mark} {}", dev.name))]);
        let Ok(list) = sessions::list(&dev.raw) else { continue };
        for s in list.iter().filter(|s| pids.contains(&s.pid)) {
            let state = if s.is_muted() { "muted" } else { "active" };
            sink.emit("raw", &[("text", format!("      Discord ({state})"))]);
        }
    }

    let pass = protect(true, outputs);
    sink.emit(if pass.sessions > 0 { "diag_muted" } else { "diag_none_muted" }, &[("n", pass.sessions.to_string())]);
}
