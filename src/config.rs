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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Microphone,
    Headset,
    Both,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IconTheme {
    Light,
    Dark,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// `None` until the user picks one in the first-run setup.
    pub language: Option<Lang>,
    pub mode: Mode,
    /// Launch with Windows, hidden in the tray.
    pub autostart: bool,
    /// Protection on/off (kept across restarts).
    pub protection: bool,
    pub icon: IconTheme,
    pub setup_done: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: None,
            mode: Mode::Both,
            autostart: true,
            protection: true,
            icon: IconTheme::Light,
            setup_done: false,
        }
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
    fn reads_the_config_written_by_the_python_releases() {
        let old = r#"{"language":"pt-BR","mode":"headset","autostart":false,"protection":true,"icon":"dark","setup_done":true}"#;
        let cfg: Config = serde_json::from_str(old).unwrap();
        assert_eq!(cfg.language, Some(Lang::PtBr));
        assert_eq!(cfg.mode, Mode::Headset);
        assert_eq!(cfg.icon, IconTheme::Dark);
        assert!(cfg.setup_done && !cfg.autostart);
    }

    #[test]
    fn missing_or_partial_files_fall_back_to_defaults() {
        let cfg: Config = serde_json::from_str(r#"{"language":"en"}"#).unwrap();
        assert_eq!(cfg.language, Some(Lang::En));
        assert_eq!(cfg.mode, Mode::Both);
        assert!(!cfg.setup_done);
    }

    #[test]
    fn roundtrip() {
        let cfg = Config { language: Some(Lang::En), mode: Mode::Microphone, ..Config::default() };
        let back: Config = serde_json::from_str(&serde_json::to_string(&cfg).unwrap()).unwrap();
        assert_eq!(cfg, back);
    }
}
