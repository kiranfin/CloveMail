//! Core of Clove Mail: models and rules without any user interface or network code.

mod accent;
mod appearance;
pub mod compose;
pub mod dates;
pub mod glance;
pub mod importance;
pub mod kinds;
pub mod mail;
pub mod mail_html;
pub mod notify;
pub mod release;
pub mod rules;
#[cfg(test)]
mod scheme_contrast;
pub mod search;
mod sentences;
mod settings;
mod shown;
pub mod snooze;
pub mod spam;
mod store;
mod text_size;
pub mod today;
mod ui_language;
mod window_place;

pub use accent::{AccentColor, Hsv, READABLE};
pub use appearance::{Accent, Appearance, ColorScheme, Corners, IconStyle, Mood, Scene, Typeface};
pub use settings::{Glance, Motion, Settings, UndoWindow};
pub use shown::{shown_line, shown_text};
pub use store::{Store, StoreError};
pub use text_size::TextSize;
pub use ui_language::{LanguageChoice, UiLanguage};
pub use window_place::WindowPlace;
