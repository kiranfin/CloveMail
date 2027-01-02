//! The views of Clove Mail on the phone. Nothing here needs Android, so that they build and
//! are tested on the PC too.

use clove_core::{Appearance, Settings, UiLanguage};
use clove_ui::{assets, showcase::Showcase, theme};
use gpui_kit::{App, AppContext as _, Entity, Window};

/// Prepares the UI toolkit, the bundled fonts and the default theme.
pub fn init(cx: &mut App) {
    gpui_kit::init(cx);
    assets::load_fonts(cx);
    theme::apply(Appearance::default(), cx);
}

/// The first view of the app, for now every component in every state.
pub fn first_view(window: &mut Window, cx: &mut App) -> Entity<Showcase> {
    let language = UiLanguage::of_locale(&sys_locale::get_locale().unwrap_or_default());
    cx.new(|cx| Showcase::new(Settings::default(), language, window, cx))
}
