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

/// Devices Discord gets muted on.
pub fn is_target(name: &str) -> bool {
    !normalize(name).is_empty() && classify(name) != Role::SonarOutput
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIC: &str = "SteelSeries Sonar - Microphone (SteelSeries Sonar Virtual Audio Device)";
    const CHAT: &str = "SteelSeries Sonar - Chat (SteelSeries Sonar Virtual Audio Device)";
    const GAMING: &str = "SteelSeries Sonar - Gaming (SteelSeries Sonar Virtual Audio Device)";

    #[test]
    fn sonar_microphone_and_original_outputs_are_muted() {
        assert!(is_target(MIC));
        assert!(is_target("Alto-falantes (Realtek(R) Audio)"));
        assert!(is_target("Speakers (Arctis Nova 7 Gen 2)"));
        assert!(is_target("LG HDR WFHD (NVIDIA High Definition Audio)"));
    }

    #[test]
    fn sonar_outputs_where_discord_is_heard_are_never_muted() {
        for name in [
            CHAT,
            GAMING,
            "SteelSeries Sonar - Media (SteelSeries Sonar Virtual Audio Device)",
            "SteelSeries Sonar - Aux (SteelSeries Sonar Virtual Audio Device)",
        ] {
            assert!(!is_target(name), "{name}");
            assert_eq!(classify(name), Role::SonarOutput);
        }
    }

    #[test]
    fn empty_names_are_ignored() {
        assert!(!is_target(""));
        assert!(!is_target("   "));
    }
}
