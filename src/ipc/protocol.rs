use crate::config::{Config, Lang};
use crate::events::Event;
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
    SetAutostart(bool),
    SetProtection(bool),
    /// `None` = protect every original output (automatic).
    SetOutputs(Option<Vec<String>>),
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

/// An output the user can choose, and whether it is currently protected.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct OutputState {
    pub id: String,
    pub name: String,
    pub selected: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct State {
    pub config: Config,
    pub running: bool,
    /// Discord sessions currently muted.
    pub muted: usize,
    /// Protected endpoints found on the last pass (0 usually means Sonar is not running).
    pub devices: usize,
    /// Original outputs available right now.
    pub outputs: Vec<OutputState>,
    pub version: String,
    pub events: Vec<Event>,
    pub last_seq: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_format_is_stable() {
        let req = Request { token: "t".into(), since: 7, command: Cmd::SetLanguage(Lang::PtBr) };
        let json = serde_json::to_string(&req).unwrap();
        assert_eq!(json, r#"{"token":"t","since":7,"command":{"cmd":"SetLanguage","arg":"pt-BR"}}"#);
        let back: Request = serde_json::from_str(&json).unwrap();
        assert!(matches!(back.command, Cmd::SetLanguage(Lang::PtBr)));
        let unit: Request = serde_json::from_str(r#"{"token":"t","since":0,"command":{"cmd":"State"}}"#).unwrap();
        assert!(matches!(unit.command, Cmd::State));
    }
}
