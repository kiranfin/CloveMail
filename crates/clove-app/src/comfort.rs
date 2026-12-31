//! What Windows is set to for those who need the screen calmer or clearer. GPUI passes
//! neither on, so it is asked here.

use windows::UI::ViewManagement::{AccessibilitySettings, UISettings};

/// The two settings of Windows the app follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Comfort {
    /// Whether Windows shows animations.
    pub animations: bool,
    /// Whether one of its themes of high contrast is on.
    pub high_contrast: bool,
}

impl Default for Comfort {
    fn default() -> Self {
        Self {
            animations: true,
            high_contrast: false,
        }
    }
}

impl Comfort {
    /// Asks Windows. What it cannot say counts as not set.
    #[must_use]
    pub fn of_windows() -> Self {
        let usual = Self::default();
        let animations = UISettings::new().and_then(|all| all.AnimationsEnabled());
        let high_contrast = AccessibilitySettings::new().and_then(|all| all.HighContrast());
        Self {
            animations: animations.unwrap_or_else(|error| {
                tracing::warn!(%error, "Windows does not say whether it animates");
                usual.animations
            }),
            high_contrast: high_contrast.unwrap_or_else(|error| {
                tracing::warn!(%error, "Windows does not say whether contrast is high");
                usual.high_contrast
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_answers_both_questions() {
        // Whatever this PC is set to, asking must not fail.
        assert!(
            UISettings::new()
                .and_then(|all| all.AnimationsEnabled())
                .is_ok()
        );
        let contrast = AccessibilitySettings::new().and_then(|all| all.HighContrast());
        assert!(contrast.is_ok(), "{contrast:?}");
    }
}
