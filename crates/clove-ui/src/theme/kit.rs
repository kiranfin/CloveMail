//! Hands our colors to the UI toolkit, so that its parts match ours.

use std::rc::Rc;

use gpui_kit::{App, component::ThemeConfig};
use serde_json::json;

use super::Theme;

pub(super) fn apply(theme: &Theme, cx: &mut App) {
    match config(theme) {
        Ok(config) => gpui_kit::component::Theme::global_mut(cx).apply_config(&Rc::new(config)),
        Err(error) => tracing::error!(%error, "the toolkit rejected the theme"),
    }
}

fn config(theme: &Theme) -> serde_json::Result<ThemeConfig> {
    let c = &theme.colors;
    let mode = if c.is_light() { "light" } else { "dark" };
    // Radii are small whole numbers.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let radius = theme.radii.menu as u8;
    serde_json::from_value(json!({
        "name": "Clove Mail",
        "mode": mode,
        "font.family": theme.appearance.typeface.interface_family(),
        "font.size": 13,
        "radius": radius,
        "colors": {
            "background": c.bg,
            "foreground": c.text,
            "border": c.line,
            "ring": c.accent,
            "muted.background": c.control,
            "muted.foreground": c.muted,
            "popover.background": c.float,
            "popover.foreground": c.text,
            "primary.background": c.primary,
            "primary.foreground": c.primary_ink,
            "secondary.background": c.control,
            "secondary.foreground": c.text,
            "accent.background": c.control,
            "accent.foreground": c.text,
            "danger.background": c.danger,
            "danger.foreground": c.danger_ink,
            "success.background": c.ok,
            "selection.background": c.marked_text(),
            "title_bar.background": c.bg,
            "title_bar.border": c.bg,
            "scrollbar.thumb.background": c.line_strong,
        },
    }))
}

#[cfg(test)]
mod tests {
    use clove_core::{Appearance, ColorScheme};

    use super::*;
    use crate::theme::{Palette, Radii};

    #[test]
    fn the_toolkit_accepts_every_scheme() {
        for scheme in ColorScheme::ALL {
            let appearance = Appearance {
                scheme,
                ..Appearance::default()
            };
            let theme = Theme {
                appearance,
                colors: Palette::load(scheme, appearance.accent),
                radii: Radii::of(appearance.corners),
            };
            assert!(config(&theme).is_ok(), "{scheme:?}");
        }
    }
}
