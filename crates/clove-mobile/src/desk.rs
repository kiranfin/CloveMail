//! What the app asks of the phone to do with files and text, so that a test can stand in.

use std::path::{Path, PathBuf};

use gpui_kit::{App, Task};

/// How saving a file ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    /// It is where the user wanted it.
    Saved,
    /// The user thought better of it.
    Dropped,
    /// It could not be written.
    Failed,
}

/// The other apps of the phone.
pub trait Desk {
    /// Hands a file to the app that shows its kind. `false` if there is none.
    fn open(&self, file: &Path) -> bool;

    /// Asks where to and puts a copy of the file there, under `name` unless the user
    /// chooses another one.
    fn save(&self, file: PathBuf, name: String, cx: &App) -> Task<Kept>;

    /// Offers `text` to the apps that take text.
    fn share(&self, text: &str);
}
