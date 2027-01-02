//! The few texts the shared components ask for.

#[path = "../../../crates/clove-app/src/strings/text.rs"]
mod text;

pub use text::{Spoken, Text};

pub const CUT: Text = Text::new("Ausschneiden", "Cut");
pub const COPY: Text = Text::new("Kopieren", "Copy");
pub const PASTE: Text = Text::new("Einfügen", "Paste");
pub const SELECT_ALL: Text = Text::new("Alles auswählen", "Select all");
