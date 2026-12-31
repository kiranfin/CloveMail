//! How large the text of mails is drawn, one value for the whole app, so that every place
//! that draws a mail follows the setting without having it handed down to it.

use clove_core::TextSize;
use gpui_kit::{App, Global};

struct Chosen(TextSize);

impl Global for Chosen {}

/// Takes over the setting.
pub(crate) fn set(size: TextSize, cx: &mut App) {
    cx.set_global(Chosen(size));
}

/// What every size of a mail is multiplied by.
pub(crate) fn factor(cx: &App) -> f32 {
    cx.try_global::<Chosen>()
        .map_or_else(TextSize::default, |chosen| chosen.0)
        .factor()
}
