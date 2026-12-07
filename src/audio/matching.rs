//! Which render devices belong to each protection mode (matched on the normalized name).

use crate::config::Mode;

/// Microphone mode: only Sonar's virtual microphone. Sonar Chat is where Discord is *heard*, so
/// muting Discord there silences everyone for the user.
const MICROPHONE: [&str; 1] = ["sonar microphone"];
/// Only the "both" mode also covers Sonar Chat (setups where Discord is heard elsewhere).
const CHAT: [&str; 1] = ["sonar chat"];
const HEADSET: [&str; 4] = ["arctis", "sonar gaming", "sonar media", "sonar aux"];

/// Lower-cases and collapses everything that is not alphanumeric into single spaces.
pub fn normalize(s: &str) -> String {
    let lowered: String =
        s.chars().map(|c| if c.is_alphanumeric() { c.to_lowercase().next().unwrap_or(c) } else { ' ' }).collect();
    lowered.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn is_target(name: &str, mode: Mode) -> bool {
    let n = normalize(name);
    if n.is_empty() {
        return false;
    }
    let hit = |list: &[&str]| list.iter().any(|k| n.contains(k));
    match mode {
        Mode::Microphone => hit(&MICROPHONE),
        Mode::Headset => hit(&HEADSET),
        Mode::Both => hit(&MICROPHONE) || hit(&HEADSET) || hit(&CHAT),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_select_the_right_devices() {
        let chat = "SteelSeries Sonar - Chat (SteelSeries Sonar Virtual Audio Device)";
        let gaming = "SteelSeries Sonar - Gaming (SteelSeries Sonar Virtual Audio Device)";
        let mic = "SteelSeries Sonar - Microphone (SteelSeries Sonar Virtual Audio Device)";
        assert!(is_target(mic, Mode::Microphone));
        assert!(!is_target(chat, Mode::Microphone), "Sonar Chat is where Discord is heard");
        assert!(!is_target(chat, Mode::Headset));
        assert!(!is_target(gaming, Mode::Microphone));
        assert!(is_target(gaming, Mode::Headset));
        assert!(is_target("Speakers (Arctis Nova 7 Gen 2)", Mode::Headset));
        assert!(is_target(chat, Mode::Both) && is_target(gaming, Mode::Both));
        assert!(!is_target("Realtek(R) Audio", Mode::Both));
    }
}
