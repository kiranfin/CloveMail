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
/// Menu entry and key that move an address one place.
pub const MOVE_UP: Text = Text::new("Nach oben", "Move up");
/// The other way.
pub const MOVE_DOWN: Text = Text::new("Nach unten", "Move down");
/// Menu entry that puts a folder at the top of the side panel.
pub const AS_FAVORITE: Text = Text::new("Als Favorit", "Add to favorites");
/// The same for one that is there.
pub const NOT_FAVORITE: Text = Text::new("Kein Favorit mehr", "Remove from favorites");
/// Menu entry that leaves a folder out of the side panel.
pub const HIDE_FOLDER: Text = Text::new("Ausblenden", "Hide");
/// The same for a hidden one, which only a favorite still shows.
pub const SHOW_FOLDER: Text = Text::new("Einblenden", "Show");
/// Menu entry of an address that opens the tab of its folders.
pub const MANAGE_FOLDERS: Text = Text::new("Ordner verwalten …", "Manage folders …");
/// Tab of the dialog of an address.
pub const TAB_ACCOUNT: Text = Text::new("Konto", "Account");
/// The other tab.
pub const TAB_FOLDERS: Text = Text::new("Ordner", "Folders");
/// Said of the box of a folder, after its name.
pub const SHOWN_IN_PANEL: Text = Text::new("angezeigt", "shown");
/// The button of the menu of a folder.
pub const FOLDER_MENU: Text = Text::new("Was mit dem Ordner geht", "What can be done with it");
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
