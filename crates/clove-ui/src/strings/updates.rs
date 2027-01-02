//! Texts of the updates.

use clove_core::UiLanguage::{English, German};

use super::{Text, language};

/// Section of the settings.
pub const SECTION_UPDATES: Text = Text::new("Updates", "Updates");
/// Below its heading.
pub const UPDATES_NOTE: Text = Text::new(
    "Neue Versionen von Clove Mail, geprüft mit einer Signatur.",
    "New versions of Clove Mail, checked with a signature.",
);
/// Switch on that page.
pub const CHECK_AT_START: Text = Text::new(
    "Beim Start nach Updates suchen",
    "Check for updates at start",
);
/// Below it.
pub const CHECK_AT_START_DETAIL: Text = Text::new(
    "Clove Mail fragt dafür GitHub nach der neuesten Version. Dabei wird nichts über dich oder \
     deine Mails gesendet.",
    "Clove Mail asks GitHub for the newest version. Nothing about you or your mails is sent.",
);
/// Button that searches now.
pub const CHECK_NOW: Text = Text::new("Jetzt suchen", "Check now");
/// While it searches.
pub const UPDATE_CHECKING: Text = Text::new("Suche nach Updates …", "Checking for updates …");
/// The search failed.
pub const UPDATE_CHECK_FAILED: Text = Text::new(
    "Nach Updates konnte nicht gesucht werden. Prüfe die Internetverbindung.",
    "Couldn't check for updates. Check the internet connection.",
);
/// Button in the settings that brings up the update dialog.
pub const SHOW_UPDATE: Text = Text::new("Anzeigen …", "Show …");

/// Title of the dialog that offers a newer version.
pub const UPDATE_TITLE: Text = Text::new("Update verfügbar", "Update available");
/// Title while the new version is loaded.
pub const UPDATING_TITLE: Text = Text::new("Clove Mail wird aktualisiert", "Updating Clove Mail");
/// Title when the new version could not be loaded.
pub const UPDATE_FAILED_TITLE: Text = Text::new("Update nicht möglich", "Update failed");
/// Button that loads and installs.
pub const UPDATE_NOW: Text = Text::new("Jetzt aktualisieren", "Update now");
/// Button that stops asking about this version.
pub const SKIP_VERSION: Text = Text::new("Diese Version überspringen", "Skip this version");
/// Button that asks again at the next start.
pub const UPDATE_LATER: Text = Text::new("Später", "Later");
/// Button and link to the release in the browser.
pub const RELEASE_PAGE: Text = Text::new("Releaseseite öffnen", "Open release page");
/// Why the portable program does not update itself.
pub const PORTABLE_NOTE: Text = Text::new(
    "Das tragbare Clove Mail aktualisiert sich nicht selbst. Die neue Version liegt auf der \
     Releaseseite.",
    "The portable Clove Mail doesn't update itself. The new version is on the release page.",
);
/// Under the notes of an update, before it is started.
pub const RESTART_NOTE: Text = Text::new(
    "Clove Mail schließt sich kurz und öffnet sich danach wieder. Entwürfe bleiben erhalten.",
    "Clove Mail closes for a moment and then opens again. Drafts are kept.",
);
/// While the file is loaded and its size is not known yet.
pub const UPDATE_LOADING: Text = Text::new("Wird geladen …", "Downloading …");
/// While the loaded file is checked.
pub const VERIFYING: Text = Text::new("Wird geprüft …", "Checking the file …");
/// The download did not get through.
pub const LOAD_UNREACHABLE: Text = Text::new(
    "Die neue Version konnte nicht geladen werden. Prüfe die Internetverbindung.",
    "The new version couldn't be downloaded. Check the internet connection.",
);
/// The file or its signature is wrong.
pub const LOAD_NOT_VERIFIED: Text = Text::new(
    "Die neue Version ließ sich nicht prüfen und wurde nicht gestartet.",
    "The new version couldn't be verified and wasn't started.",
);
/// The file could not be written.
pub const LOAD_NOT_SAVED: Text = Text::new(
    "Die neue Version konnte nicht gespeichert werden.",
    "The new version couldn't be saved.",
);

/// No newer version.
#[must_use]
pub fn up_to_date(version: &str) -> String {
    match language() {
        German => format!("Clove Mail {version} ist auf dem neuesten Stand."),
        English => format!("Clove Mail {version} is up to date."),
    }
}

/// A newer version, in the dialog and the settings.
#[must_use]
pub fn newer_version(version: &str, current: &str) -> String {
    match language() {
        German => format!("Clove Mail {version} ist verfügbar, installiert ist {current}."),
        English => format!("Clove Mail {version} is available, you have {current}."),
    }
}

/// How far the download is.
#[must_use]
pub fn update_loading(percent: u64) -> String {
    match language() {
        German => format!("Wird geladen, {percent} %"),
        English => format!("Downloading, {percent}%"),
    }
}

/// The row of the settings with the version that is running.
#[must_use]
pub fn installed_version(version: &str) -> String {
    match language() {
        German => format!("Installiert ist Clove Mail {version}"),
        English => format!("You have Clove Mail {version}"),
    }
}
