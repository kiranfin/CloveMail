//! The texts of selecting and moving mails, and of making and changing folders.

use super::Text;

/// Tool and menu entry.
pub const MOVE: Text = Text::new("Verschieben", "Move");
/// Why the tool is grey.
pub const MOVE_ONE_ADDRESS: Text = Text::new(
    "Verschieben geht nur innerhalb einer Adresse",
    "Mails can only be moved within one address",
);
/// After the count of the picked mails.
pub const SELECTED: Text = Text::new("Mails ausgewählt", "mails selected");
/// The same for one ticked box.
pub const ONE_SELECTED: Text = Text::new("Mail ausgewählt", "mail selected");
/// Above the list, the button that gives every row a box.
pub const PICKING: Text = Text::new("Auswählen", "Select");
/// Its tooltip.
pub const PICKING_TIP: Text =
    Text::new("Mails mit der Maus auswählen", "Select mail with the mouse");
/// The same button while the boxes are shown.
pub const PICKING_DONE: Text = Text::new("Fertig", "Done");
/// Its tooltip.
pub const PICKING_DONE_TIP: Text = Text::new("Auswahl beenden", "Stop selecting");
/// The box above all rows.
pub const PICK_ALL: Text = Text::new("Alle auswählen", "Select all");
/// After the count beside that box.
pub const PICKED: Text = Text::new("ausgewählt", "selected");
/// Below it.
pub const SELECTED_HINT: Text = Text::new(
    "Ziehe sie auf einen Ordner oder wähle oben, was passieren soll.",
    "Drag them to a folder or choose above what shall happen.",
);
/// The button that keeps only one.
pub const CLEAR_SELECTION: Text = Text::new("Auswahl aufheben", "Clear selection");
/// The smallest line below it.
pub const SELECTION_KEYS: Text = Text::new(
    "Umschalt wählt einen Bereich, Strg einzelne Mails",
    "Shift picks a range, Ctrl single mails",
);
/// Title of the search for a folder, for one mail.
pub const MOVE_ONE: Text = Text::new("Mail verschieben", "Move mail");
/// The same after the count, for several.
pub const MOVE_MANY: Text = Text::new("Mails verschieben", "mails: move");
/// The field of the search.
pub const FOLDER_SEARCH: Text = Text::new("Ordner suchen", "Search folders");
/// In place of the folders.
pub const NO_FOLDER_FOUND: Text = Text::new("Kein Ordner passt", "No folder matches");
/// Below the folders.
pub const MOVE_HINT: Text = Text::new(
    "Enter verschiebt    Esc schließt",
    "Enter moves    Esc closes",
);
/// One mail, at the start of what happened to it.
pub const ONE_MOVED: Text = Text::new("Mail", "Mail");
/// Before the name of the folder.
pub const MOVED_TO: Text = Text::new("nach", "moved to");
/// After the name of the folder.
pub const MOVED_END: Text = Text::new("verschoben", "");
/// After the count.
pub const WERE_ARCHIVED: Text = Text::new("archiviert", "archived");
/// After the count.
pub const WERE_TRASHED: Text = Text::new("in den Papierkorb verschoben", "moved to the trash");

/// The last line below the folders of an address.
pub const NEW_FOLDER: Text = Text::new("Neuer Ordner", "New folder");
/// Menu entry.
pub const NEW_SUBFOLDER: Text = Text::new("Neuer Unterordner", "New subfolder");
/// Menu entry.
pub const RENAME_FOLDER: Text = Text::new("Umbenennen", "Rename");
/// Menu entry.
pub const DELETE_FOLDER: Text = Text::new("Ordner löschen", "Delete folder");
/// Menu entry that opens the uses.
pub const USE_AS: Text = Text::new("Verwenden als", "Use as");
/// Title of the dialog.
pub const RENAME_TITLE: Text = Text::new("Ordner umbenennen", "Rename folder");
/// The field of the name.
pub const FOLDER_NAME: Text = Text::new("Name", "Name");
/// Main button for a new folder.
pub const CREATE: Text = Text::new("Anlegen", "Create");
/// Main button for another name.
pub const RENAME: Text = Text::new("Umbenennen", "Rename");
/// Main button of the question.
pub const REMOVE_FOLDER: Text = Text::new("Löschen", "Delete");
/// The button that does nothing.
pub const CANCEL_FOLDER: Text = Text::new("Abbrechen", "Cancel");
/// While the server is asked.
pub const FOLDER_WORKING: Text = Text::new("Einen Moment …", "One moment …");
/// The question about a folder without mails.
pub const DELETE_EMPTY: Text = Text::new("Der Ordner ist leer.", "The folder is empty.");
/// After the count of the mails of a folder that shall go.
pub const DELETE_MAILS: Text = Text::new(
    "Mails darin kommen in den Papierkorb, dann wird der Ordner gelöscht.",
    "mails in it go to the trash, then the folder is deleted.",
);
/// The same for one mail.
pub const DELETE_ONE_MAIL: Text = Text::new(
    "Die Mail darin kommt in den Papierkorb, dann wird der Ordner gelöscht.",
    "The mail in it goes to the trash, then the folder is deleted.",
);
/// Why a folder cannot be deleted.
pub const HAS_SUBFOLDERS: Text = Text::new(
    "Lösche zuerst die Ordner darunter.",
    "Delete the folders below it first.",
);
/// Nothing was typed.
pub const NAME_EMPTY: Text = Text::new("Gib einen Namen ein.", "Type a name.");
/// The name is too long.
pub const NAME_LONG: Text = Text::new("Der Name ist zu lang.", "The name is too long.");
/// The name holds a sign it cannot.
pub const NAME_FORBIDDEN: Text = Text::new(
    "Der Name enthält ein Zeichen, das der Server nicht nimmt.",
    "The name holds a sign the server does not take.",
);
/// There is one of that name.
pub const NAME_TAKEN: Text = Text::new(
    "Einen Ordner mit diesem Namen gibt es schon.",
    "There is a folder of that name already.",
);
/// The server said no.
pub const FOLDER_REFUSED: Text =
    Text::new("Der Server hat das abgelehnt.", "The server refused that.");
