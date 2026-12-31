//! The texts of the folders of an address and of their pages.

use super::Text;

/// The inbox among the folders of an address.
pub const FOLDER_INBOX: Text = Text::new("Eingang", "Inbox");
/// The sent folder.
pub const FOLDER_SENT: Text = Text::new("Gesendet", "Sent");
/// The archive folder.
pub const FOLDER_ARCHIVE: Text = Text::new("Archiv", "Archive");
/// The spam folder.
pub const FOLDER_SPAM: Text = Text::new("Spam", "Spam");
/// The trash folder.
pub const FOLDER_TRASH: Text = Text::new("Papierkorb", "Trash");
/// The button that opens an address or a folder.
pub const SHOW_FOLDERS: Text = Text::new("Ordner anzeigen", "Show folders");
/// The same button once it is open.
pub const HIDE_FOLDERS: Text = Text::new("Ordner ausblenden", "Hide folders");
/// Below an opened address while its folders are on the way.
pub const FOLDERS_LOADING: Text = Text::new("Ordner werden geladen …", "Loading folders …");
/// The same when they could not be fetched.
pub const FOLDERS_FAILED: Text = Text::new("Ordner nicht geladen", "Folders not loaded");
/// The same when there are none.
pub const NO_FOLDERS: Text = Text::new("Keine Ordner", "No folders");
/// In place of the list of an empty folder.
pub const FOLDER_EMPTY: Text = Text::new("Dieser Ordner ist leer", "This folder is empty");
/// In front of the recipients of a sent mail.
pub const TO_PREFIX: Text = Text::new("An: ", "To: ");
/// Why the mails of the archive cannot be archived.
pub const ALREADY_ARCHIVED: Text = Text::new(
    "Diese Mail liegt schon im Archiv",
    "This mail is in the archive already",
);
/// Why the mails of the trash cannot be moved there.
pub const ALREADY_TRASHED: Text = Text::new(
    "Diese Mail liegt schon im Papierkorb",
    "This mail is in the trash already",
);
