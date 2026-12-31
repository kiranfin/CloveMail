//! Whether "at a glance" is wanted, one value for the whole app, so that the reader and the
//! start page follow the setting without having it handed down to them.

use clove_core::Glance;
use gpui_kit::{App, Global};

struct Wanted(Glance);

impl Global for Wanted {}

/// Takes over the setting.
pub(crate) fn set(glance: Glance, cx: &mut App) {
    cx.set_global(Wanted(glance));
}

/// What the setting says; shown as long as nothing was said.
pub(crate) fn get(cx: &App) -> Glance {
    cx.try_global::<Wanted>()
        .map_or_else(Glance::default, |wanted| wanted.0)
}
