//! Persistent settings (`%APPDATA%\SonarDiscordFix\config.json`).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const APP_ID: &str = "SonarDiscordFix";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lang {
    #[serde(rename = "pt-BR")]
    PtBr,
    #[serde(rename = "en")]
    En,
}

/// Unknown keys in an existing file (e.g. the old `mode` and `icon`) are ignored.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// `None` until the user picks one in the first-run setup.
    pub language: Option<Lang>,
    /// Launch with Windows, hidden in the tray.
    pub autostart: bool,
    /// Protection on/off (kept across restarts).
    pub protection: bool,
    /// Original outputs to protect, as endpoint ids. `None` = every output (automatic, includes
    /// ones that appear later, such as a USB headset).
    pub outputs: Option<Vec<String>>,
    pub setup_done: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self { language: None, autostart: true, protection: true, outputs: None, setup_done: false }
    }
}

/// Directory for config and the daemon endpoint file. `SONARFIX_DIR` overrides it (tests).
pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("SONARFIX_DIR") {
        return PathBuf::from(dir);
    }
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join(APP_ID)
}

fn config_path() -> PathBuf {
    data_dir().join("config.json")
}

impl Config {
    pub fn load() -> Self {
        std::fs::read_to_string(config_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = std::fs::create_dir_all(data_dir());
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(config_path(), json);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_configs_written_by_earlier_releases() {
        // v2/v3.0 also stored `mode` and `icon`; they are simply ignored now.
        let old = r#"{"language":"pt-BR","mode":"headset","autostart":false,"protection":true,"icon":"dark","setup_done":true}"#;
        let cfg: Config = serde_json::from_str(old).unwrap();
        assert_eq!(cfg.language, Some(Lang::PtBr));
        assert!(cfg.setup_done && !cfg.autostart && cfg.protection);
    }

    #[test]
    fn missing_or_partial_files_fall_back_to_defaults() {
        let cfg: Config = serde_json::from_str(r#"{"language":"en"}"#).unwrap();
        assert_eq!(cfg.language, Some(Lang::En));
        assert!(!cfg.setup_done && cfg.autostart);
    }

    #[test]
    fn roundtrip() {
        let cfg = Config { language: Some(Lang::En), setup_done: true, ..Config::default() };
        let back: Config = serde_json::from_str(&serde_json::to_string(&cfg).unwrap()).unwrap();
        assert_eq!(cfg, back);
    }
}
