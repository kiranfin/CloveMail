//! The choices that survive a restart.

use serde::{Deserialize, Serialize};

use crate::{Appearance, LanguageChoice, WindowPlace, notify::Notifications};

/// Whether the app moves things that do not have to move.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Motion {
    /// Lists glide with the wheel.
    #[default]
    Full,
    /// Lists jump, and nothing else moves that does not have to.
    Reduced,
}

/// Whether the sentences of a mail that matter are shown, above it and on the start page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Glance {
    /// They are shown.
    #[default]
    Shown,
    /// Neither place shows them.
    Hidden,
}

/// How long a sent mail can be taken back before it goes out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UndoWindow {
    /// It goes out at once.
    Off,
    /// Five seconds.
    Five,
    /// Ten seconds.
    #[default]
    Ten,
    /// Thirty seconds.
    Thirty,
}

impl UndoWindow {
    /// Every choice, the shortest first.
    pub const ALL: [Self; 4] = [Self::Off, Self::Five, Self::Ten, Self::Thirty];

    /// How long the mail waits.
    #[must_use]
    pub const fn seconds(self) -> i64 {
        match self {
            Self::Off => 0,
            Self::Five => 5,
            Self::Ten => 10,
            Self::Thirty => 30,
        }
    }
}

/// Everything in `settings.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Colors, fonts, icons, corners and picture.
    pub appearance: Appearance,
    /// The look the user saved as a mood of their own.
    pub own_mood: Option<Appearance>,
    /// The language of the app.
    pub language: LanguageChoice,
    /// Whether the side panel is folded to its icons.
    pub sidebar_narrow: bool,
    /// Whether lists glide with the wheel.
    pub motion: Motion,
    /// Whether mails are shown "at a glance".
    pub glance: Glance,
    /// Where the main window was; without it the window opens in the middle.
    pub window: Option<WindowPlace>,
    /// The number of the account the last new mail was written from.
    pub last_sender: Option<i64>,
    /// How long a sent mail can be taken back.
    pub undo: UndoWindow,
    /// Which messages Windows shows.
    pub notifications: Notifications,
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
        assert_eq!(settings.own_mood, None);
        assert_eq!(settings.language, LanguageChoice::System);
        assert_eq!(settings.motion, Motion::Full);
        assert_eq!(settings.glance, Glance::Shown);
        assert_eq!(settings.window, None);
        assert_eq!(settings.undo.seconds(), 10);
        assert_eq!(settings.notifications, Notifications::default());
    }

    #[test]
    fn a_part_of_the_look_keeps_the_rest_at_its_default() {
        let saved = r#"{"appearance":{"scheme":"Hell"}}"#;
        let settings: Settings = serde_json::from_str(saved).unwrap();
        assert_eq!(settings.appearance.scheme, ColorScheme::Hell);
        assert_eq!(settings.appearance.corners, Corners::Weich);
    }
}
