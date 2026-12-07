//! Windows Core Audio (WASAPI): find the render devices of a protection mode and mute
//! Discord's audio sessions on them.

mod devices;
mod matching;
mod processes;
mod sessions;

use crate::config::Mode;
use crate::events::Sink;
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

/// Mutes/unmutes every Discord session on the devices covered by `mode`.
/// Returns how many sessions were touched. Requires COM on the calling thread.
pub fn set_discord_muted(mode: Mode, mute: bool) -> usize {
    let pids = processes::discord_pids(&processes::snapshot());
    if pids.is_empty() {
        return 0;
    }
    let Ok(devs) = devices::list_render() else { return 0 };
    let mut total = 0;
    for dev in devs.iter().filter(|d| matching::is_target(&d.name, mode)) {
        let Ok(list) = sessions::list(&dev.raw) else { continue };
        for s in list.iter().filter(|s| pids.contains(&s.pid)) {
            if s.set_mute(mute) {
                total += 1;
            }
        }
    }
    total
}

pub fn unmute_all() {
    set_discord_muted(Mode::Both, false);
}

/// Gives Discord its sound back on every device that is *not* covered by `mode`. A mute lives
/// as long as the audio session, so anything muted by another mode (or by an earlier release)
/// would otherwise stay silent until Discord reconnects. Requires COM on the calling thread.
pub fn release_untargeted(mode: Mode) {
    let pids = processes::discord_pids(&processes::snapshot());
    if pids.is_empty() {
        return;
    }
    let Ok(devs) = devices::list_render() else { return };
    for dev in devs.iter().filter(|d| !matching::is_target(&d.name, mode)) {
        let Ok(list) = sessions::list(&dev.raw) else { continue };
        for s in list.iter().filter(|s| pids.contains(&s.pid) && s.is_muted()) {
            s.set_mute(false);
        }
    }
}

/// Manual "detect and fix": lists the devices/sessions, then tries one mute pass.
pub fn diagnose(sink: &dyn Sink, mode: Mode) {
    let _com = ComGuard::new();
    let procs = processes::snapshot();
    let pids = processes::discord_pids(&procs);
    if pids.is_empty() {
        sink.emit("diag_no_discord", &[]);
        return;
    }
    let mut sorted: Vec<_> = pids.iter().copied().collect();
    sorted.sort_unstable();
    let pid_list = sorted.iter().map(u32::to_string).collect::<Vec<_>>().join(", ");
    sink.emit("diag_discord", &[("pids", pid_list)]);

    let Ok(devs) = devices::list_render() else {
        sink.emit("diag_enum_fail", &[]);
        return;
    };
    let mut targets = Vec::new();
    for dev in &devs {
        let is_target = matching::is_target(&dev.name, mode);
        let mark = if is_target { ">>" } else { "  " };
        sink.emit("raw", &[("text", format!("{mark} {}", dev.name))]);
        if is_target {
            targets.push(dev);
        }
    }
    if targets.is_empty() {
        sink.emit("diag_no_devices", &[]);
        return;
    }
    sink.emit("diag_devices", &[("n", targets.len().to_string())]);

    for dev in targets {
        let Ok(list) = sessions::list(&dev.raw) else { continue };
        for s in &list {
            let name = procs
                .iter()
                .find(|p| p.pid == s.pid)
                .map(|p| p.name.clone())
                .unwrap_or_else(|| format!("PID {}", s.pid));
            let tag = if pids.contains(&s.pid) { "DISCORD " } else { "" };
            let state = if s.is_muted() { "muted" } else { "active" };
            sink.emit("raw", &[("text", format!("   [{}] {tag}{name} ({state})", dev.name))]);
        }
    }

    // Discord's state on the devices we leave alone (shows what the user is hearing).
    for dev in devs.iter().filter(|d| !matching::is_target(&d.name, mode)) {
        let Ok(list) = sessions::list(&dev.raw) else { continue };
        for s in list.iter().filter(|s| pids.contains(&s.pid)) {
            let state = if s.is_muted() { "muted" } else { "active" };
            sink.emit("raw", &[("text", format!("   [{}] DISCORD ({state}) — not touched", dev.name))]);
        }
    }

    let n = set_discord_muted(mode, true);
    sink.emit(if n > 0 { "diag_muted" } else { "diag_none_muted" }, &[("n", n.to_string())]);
}
