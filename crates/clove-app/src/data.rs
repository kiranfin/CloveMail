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

/// The mail database: in `CLOVE_DATA_DIR` if set, otherwise below `%LOCALAPPDATA%`, which
/// does not travel with a roaming profile, as mails are large.
#[must_use]
pub fn database_file() -> PathBuf {
    let from_variable = |name: &str| std::env::var_os(name).map(PathBuf::from);
    from_variable("CLOVE_DATA_DIR")
        .or_else(|| from_variable("LOCALAPPDATA").map(|folder| folder.join("CloveMail")))
        .unwrap_or_else(data_folder)
        .join("mail.db")
}

/// Where saving a file starts.
#[must_use]
pub fn downloads_folder() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map_or_else(data_folder, |home| PathBuf::from(home).join("Downloads"))
}

/// What passwords are saved under. A run on another data folder keeps its own, so that it
/// cannot change the ones of the installed app.
#[must_use]
pub fn password_service() -> &'static str {
    if std::env::var_os("CLOVE_DATA_DIR").is_some() {
        "CloveMail-dev"
    } else {
        "CloveMail"
    }
}
