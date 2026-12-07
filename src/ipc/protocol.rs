use crate::config::{Config, Lang, Mode};
use crate::events::Event;
use crate::update::UpdateInfo;
use serde::{Deserialize, Serialize};

/// Where the daemon advertises how to reach it.
#[derive(Serialize, Deserialize)]
pub struct Endpoint {
    pub port: u16,
    pub token: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "cmd", content = "arg")]
pub enum Cmd {
    /// Only fetch the state.
    State,
    SetLanguage(Lang),
    SetMode(Mode),
    SetAutostart(bool),
    SetProtection(bool),
    SetAutoUpdate(bool),
    /// Look for a newer release now (and download it).
    CheckUpdate,
    /// Run the downloaded installer (the app quits and comes back updated).
    InstallUpdate,
    CompleteSetup,
    Diagnose,
    Quit,
}

#[derive(Serialize, Deserialize)]
pub struct Request {
    pub token: String,
    /// The client already has events up to this sequence number.
    pub since: u64,
    pub command: Cmd,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct State {
    pub config: Config,
    pub running: bool,
    pub muted: usize,
    pub version: String,
    #[serde(default)]
    pub update: UpdateInfo,
    pub events: Vec<Event>,
    pub last_seq: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_format_is_stable() {
        let req = Request { token: "t".into(), since: 7, command: Cmd::SetMode(crate::config::Mode::Headset) };
        let json = serde_json::to_string(&req).unwrap();
        assert_eq!(json, r#"{"token":"t","since":7,"command":{"cmd":"SetMode","arg":"headset"}}"#);
        let back: Request = serde_json::from_str(&json).unwrap();
        assert!(matches!(back.command, Cmd::SetMode(crate::config::Mode::Headset)));
        let unit: Request = serde_json::from_str(r#"{"token":"t","since":0,"command":{"cmd":"State"}}"#).unwrap();
        assert!(matches!(unit.command, Cmd::State));
    }
}
