//! The texts of what is done with mails and their files.

use super::Text;

/// Tool and menu entry.
pub const ARCHIVE: Text = Text::new("Archivieren", "Archive");
/// Tool and menu entry. The mail goes to the trash of the server.
pub const DELETE: Text = Text::new("Löschen", "Delete");
/// Tool and menu entry.
pub const MARK_READ: Text = Text::new("Als gelesen", "Mark read");
/// Tool and menu entry.
pub const MARK_UNREAD: Text = Text::new("Als ungelesen", "Mark unread");
/// Key that archives.
pub const ARCHIVE_KEY: &str = "E";
/// Key that deletes.
pub const DELETE_KEY: Text = Text::new("Entf", "Del");
/// Key that marks as read or unread.
pub const SEEN_KEY: &str = "U";
/// Why the tools are grey.
pub const PICK_FIRST: Text = Text::new("Erst eine Mail auswählen", "Pick a mail first");
/// A change could not be written.
pub const ACTION_FAILED: Text = Text::new(
    "Das konnte nicht gespeichert werden.",
    "This could not be saved.",
);
/// The server did not take a change.
pub const CHANGE_REFUSED: Text = Text::new(
    "Der Server hat eine Änderung abgelehnt. Die Mail steht wieder wie dort.",
    "The server refused a change. The mail is shown as it has it.",
);

/// While a file comes from the server.
pub const SAVING_FILE: Text = Text::new("Anhang wird geladen …", "Loading the file …");
/// Before the name of a saved file.
pub const FILE_SAVED: Text = Text::new("Gespeichert:", "Saved:");
/// The file could not be written.
pub const FILE_NOT_WRITTEN: Text = Text::new(
    "Der Anhang konnte nicht gespeichert werden.",
    "The file could not be saved.",
);
/// Said for a file of a mail, before its name.
pub const SAVE_FILE: Text = Text::new("Anhang speichern", "Save attachment");
/// Said for a file of a mail that may be opened.
pub const OPEN_FILE: Text = Text::new("Anhang öffnen", "Open attachment");
/// A file of a kind that is never opened from here.
pub const FILE_BLOCKED: Text = Text::new(
    "Diese Art Datei wird nicht direkt geöffnet, weil sie etwas ausführen kann. Du kannst sie \
     speichern.",
    "This kind of file is not opened directly, as it may run something. You can save it.",
);
/// The file could not be opened.
pub const FILE_NOT_OPENED: Text = Text::new(
    "Der Anhang konnte nicht geöffnet werden.",
    "The file could not be opened.",
);
/// Between the whole and the tenths of a number.
pub const DECIMAL_SIGN: Text = Text::new(",", ".");
