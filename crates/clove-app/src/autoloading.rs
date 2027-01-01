//! Whether pictures from the web load without a click, one value for the whole app, so that
//! the reader follows the setting without having it handed down to it.

use gpui_kit::{App, Global};

/// The setting as it is now.
pub(crate) struct Autoloading(bool);

impl Global for Autoloading {}

/// Takes over the setting.
pub(crate) fn set(wanted: bool, cx: &mut App) {
    cx.set_global(Autoloading(wanted));
}

/// What the setting says; off as long as nothing was said.
pub(crate) fn get(cx: &App) -> bool {
    cx.try_global::<Autoloading>().is_some_and(|on| on.0)
}
