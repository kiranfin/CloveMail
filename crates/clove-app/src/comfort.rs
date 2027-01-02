//! Asks Windows what it is set to, GPUI passes neither setting on.

use windows::UI::ViewManagement::{AccessibilitySettings, UISettings};

pub use clove_ui::comfort::Comfort;

/// Asks Windows. What it cannot say counts as not set.
#[must_use]
pub fn of_windows() -> Comfort {
    let usual = Comfort::default();
    let animations = UISettings::new().and_then(|all| all.AnimationsEnabled());
    let high_contrast = AccessibilitySettings::new().and_then(|all| all.HighContrast());
    Comfort {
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
