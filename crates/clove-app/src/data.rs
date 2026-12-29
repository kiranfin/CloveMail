//! Where the app keeps what it remembers.

use std::path::PathBuf;

/// The file with the settings.
pub const SETTINGS: &str = "settings.json";

/// The data folder: `CLOVE_DATA_DIR` if set, otherwise `%APPDATA%\CloveMail`.
#[must_use]
pub fn data_folder() -> PathBuf {
    let from_variable = |name: &str| std::env::var_os(name).map(PathBuf::from);
    from_variable("CLOVE_DATA_DIR")
        .or_else(|| from_variable("APPDATA").map(|folder| folder.join("CloveMail")))
        .unwrap_or_else(|| PathBuf::from(".clove-data"))
}
