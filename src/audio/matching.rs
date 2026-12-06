//! Which render devices belong to each protection mode (matched on the normalized name).

use crate::config::Mode;

const MICROPHONE: [&str; 2] = ["sonar microphone", "sonar chat"];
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
        Mode::Both => hit(&MICROPHONE) || hit(&HEADSET),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_select_the_right_devices() {
        let chat = "SteelSeries Sonar - Chat (SteelSeries Sonar Virtual Audio Device)";
        let gaming = "SteelSeries Sonar - Gaming (SteelSeries Sonar Virtual Audio Device)";
        assert!(is_target(chat, Mode::Microphone));
        assert!(!is_target(gaming, Mode::Microphone));
        assert!(is_target(gaming, Mode::Headset));
        assert!(is_target("Speakers (Arctis Nova 7 Gen 2)", Mode::Headset));
        assert!(is_target(chat, Mode::Both) && is_target(gaming, Mode::Both));
        assert!(!is_target("Realtek(R) Audio", Mode::Both));
    }
}
