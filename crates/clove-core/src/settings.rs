//! The choices that survive a restart.

use serde::{Deserialize, Serialize};

use crate::{Appearance, LanguageChoice, WindowPlace};

/// Whether the app moves things that do not have to move.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Motion {
    /// Lists glide with the wheel.
    #[default]
    Full,
    /// Lists jump, and nothing else moves that does not have to.
    Reduced,
}

/// Everything in `settings.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Colors, fonts, icons, corners and picture.
    pub appearance: Appearance,
    /// The language of the app.
    pub language: LanguageChoice,
    /// Whether the side panel is folded to its icons.
    pub sidebar_narrow: bool,
    /// Whether lists glide with the wheel.
    pub motion: Motion,
    /// Where the main window was; without it the window opens in the middle.
    pub window: Option<WindowPlace>,
    /// The number of the account the last new mail was written from.
    pub last_sender: Option<i64>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ColorScheme, Corners};

    #[test]
    fn missing_values_fall_back_to_the_defaults() {
        let settings: Settings = serde_json::from_str(r#"{"sidebar_narrow":true}"#).unwrap();
        assert!(settings.sidebar_narrow);
        assert_eq!(settings.appearance, Appearance::default());
        assert_eq!(settings.language, LanguageChoice::System);
        assert_eq!(settings.motion, Motion::Full);
        assert_eq!(settings.window, None);
    }

    #[test]
    fn a_part_of_the_look_keeps_the_rest_at_its_default() {
        let saved = r#"{"appearance":{"scheme":"Hell"}}"#;
        let settings: Settings = serde_json::from_str(saved).unwrap();
        assert_eq!(settings.appearance.scheme, ColorScheme::Hell);
        assert_eq!(settings.appearance.corners, Corners::Weich);
    }
}
