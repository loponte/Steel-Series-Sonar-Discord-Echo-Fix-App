//! "Start with Windows": a per-user `Run` registry value that launches the tray service.

use crate::config::APP_ID;
use winreg::enums::{HKEY_CURRENT_USER, KEY_SET_VALUE};
use winreg::RegKey;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Value name used by the first (Python) releases.
const LEGACY: [&str; 1] = ["SteelSeries Sonar Discord Echo Fix"];

fn command() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    Some(format!("\"{}\" --background", exe.display()))
}

pub fn set(enable: bool) {
    // Test runs (custom data dir) must not touch the user's real startup entry.
    if std::env::var_os("SONARFIX_DIR").is_some() {
        return;
    }
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(key) = hkcu.open_subkey_with_flags(RUN_KEY, KEY_SET_VALUE) else { return };
    for old in LEGACY {
        let _ = key.delete_value(old);
    }
    if enable {
        if let Some(cmd) = command() {
            let _ = key.set_value(APP_ID, &cmd);
        }
    } else {
        let _ = key.delete_value(APP_ID);
    }
}
