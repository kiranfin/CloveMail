//! The views of Clove Mail on the phone. Nothing here needs Android, so that they build and
//! are tested on the PC too.

mod app;
mod day;
pub mod desk;
pub mod nav;
pub mod saved;

use clove_core::{Appearance, UiLanguage};
use clove_ui::{assets, strings, theme};
use gpui_kit::{App, AppContext as _, Entity, Window};

pub use app::{Device, Phone};

/// Prepares the UI toolkit, the bundled fonts, the language and the default look.
pub fn init(cx: &mut App) {
    gpui_kit::init(cx);
    assets::load_fonts(cx);
    strings::speak(UiLanguage::of_locale(
        &sys_locale::get_locale().unwrap_or_default(),
    ));
    theme::apply(Appearance::default(), cx);
}

/// The view of the app, as `device` describes the phone it runs on.
pub fn first_view(device: Device, window: &mut Window, cx: &mut App) -> Entity<Phone> {
    cx.new(|cx| Phone::new(device, window, cx))
}
