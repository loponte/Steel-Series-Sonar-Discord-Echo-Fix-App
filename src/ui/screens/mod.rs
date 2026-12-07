//! One module per screen. Each exposes `show(app, ui)`.

pub mod activity;
pub mod dashboard;
pub mod settings;
pub mod setup;

use crate::config::Mode;

/// Locale keys for a mode's title and description.
pub fn mode_keys(mode: Mode) -> (&'static str, &'static str) {
    match mode {
        Mode::Microphone => ("m_mic", "m_mic_d"),
        Mode::Headset => ("m_hs", "m_hs_d"),
        Mode::Both => ("m_both", "m_both_d"),
    }
}

pub const MODES: [Mode; 3] = [Mode::Microphone, Mode::Headset, Mode::Both];
