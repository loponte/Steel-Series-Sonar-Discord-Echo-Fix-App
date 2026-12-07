//! Which render (output) endpoints Discord must be muted on.
//!
//! What fixes the screen-share echo is muting Discord on:
//!   * **SteelSeries Sonar - Microphone** (Sonar's virtual mic), and
//!   * the user's **original output** (their real speakers/headset, i.e. any output that is
//!     *not* a Sonar virtual device).
//!
//! Discord must stay audible on Sonar's own Chat/Gaming/Media/Aux outputs: that is where the
//! user hears it, so those are never muted.

/// Lower-cases and collapses everything that is not alphanumeric into single spaces.
pub fn normalize(s: &str) -> String {
    let lowered: String =
        s.chars().map(|c| if c.is_alphanumeric() { c.to_lowercase().next().unwrap_or(c) } else { ' ' }).collect();
    lowered.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Sonar's virtual microphone: muted.
    SonarMicrophone,
    /// Sonar's virtual outputs (Chat, Gaming, Media, Aux): where Discord is heard, never muted.
    SonarOutput,
    /// Any other output (the user's real speakers/headset): muted.
    Original,
}

pub fn classify(name: &str) -> Role {
    let n = normalize(name);
    if n.contains("sonar microphone") {
        Role::SonarMicrophone
    } else if n.contains("steelseries sonar") || n.contains("sonar virtual") {
        Role::SonarOutput
    } else {
        Role::Original
    }
}

/// Which "original" outputs are protected: `None` = every one (automatic, includes outputs that
/// appear later, e.g. a USB headset), `Some(ids)` = exactly those endpoint ids.
pub type Outputs = Option<Vec<String>>;

pub fn is_selected(outputs: &Outputs, id: &str) -> bool {
    outputs.as_ref().is_none_or(|ids| ids.iter().any(|i| i == id))
}

/// Devices Discord gets muted on.
pub fn is_target(name: &str, id: &str, outputs: &Outputs) -> bool {
    match classify(name) {
        _ if normalize(name).is_empty() => false,
        Role::SonarMicrophone => true,
        Role::SonarOutput => false,
        Role::Original => is_selected(outputs, id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIC: &str = "SteelSeries Sonar - Microphone (SteelSeries Sonar Virtual Audio Device)";
    const CHAT: &str = "SteelSeries Sonar - Chat (SteelSeries Sonar Virtual Audio Device)";
    const GAMING: &str = "SteelSeries Sonar - Gaming (SteelSeries Sonar Virtual Audio Device)";

    #[test]
    fn sonar_microphone_and_original_outputs_are_muted_by_default() {
        let auto: Outputs = None;
        assert!(is_target(MIC, "mic", &auto));
        assert!(is_target("Alto-falantes (Realtek(R) Audio)", "a", &auto));
        assert!(is_target("Speakers (Arctis Nova 7 Gen 2)", "b", &auto));
        assert!(is_target("LG HDR WFHD (NVIDIA High Definition Audio)", "c", &auto));
    }

    #[test]
    fn explicit_selection_limits_the_original_outputs_but_never_the_sonar_mic() {
        let chosen: Outputs = Some(vec!["usb".to_string()]);
        assert!(is_target(MIC, "mic", &chosen), "the Sonar microphone is always protected");
        assert!(is_target("USB Headset", "usb", &chosen));
        assert!(!is_target("Alto-falantes (Realtek(R) Audio)", "realtek", &chosen));
    }

    #[test]
    fn sonar_outputs_where_discord_is_heard_are_never_muted() {
        for name in [
            CHAT,
            GAMING,
            "SteelSeries Sonar - Media (SteelSeries Sonar Virtual Audio Device)",
            "SteelSeries Sonar - Aux (SteelSeries Sonar Virtual Audio Device)",
        ] {
            assert!(!is_target(name, "x", &None), "{name}");
            assert!(!is_target(name, "x", &Some(vec!["x".to_string()])), "{name}");
            assert_eq!(classify(name), Role::SonarOutput);
        }
    }

    #[test]
    fn empty_names_are_ignored() {
        assert!(!is_target("", "", &None));
        assert!(!is_target("   ", "", &None));
    }
}
