//! The active look: design tokens as colors, shared with the UI toolkit.

mod kit;
mod palette;
mod radii;

use clove_core::Appearance;
use gpui_kit::{App, Global};

pub use palette::Palette;
pub(crate) use palette::opaque;
pub use radii::Radii;

use crate::components::set_icon_style;

/// What the app currently looks like.
#[derive(Debug, Clone)]
pub struct Theme {
    /// The user's choices.
    pub appearance: Appearance,
    /// Colors that follow from them.
    pub colors: Palette,
    /// Rounding that follows from them.
    pub radii: Radii,
}

impl Global for Theme {}

/// Switches the whole app to another look, effective with the next frame.
pub fn apply(appearance: Appearance, cx: &mut App) {
    let theme = Theme {
        appearance,
        colors: Palette::load(appearance.scheme, appearance.accent),
        radii: Radii::of(appearance.corners),
    };
    set_icon_style(appearance.icons);
    kit::apply(&theme, cx);
    cx.set_global(theme);
    cx.refresh_windows();
}

/// The active theme. [`apply`] has to run once before the first window opens.
#[must_use]
pub fn current(cx: &App) -> &Theme {
    cx.global::<Theme>()
}
