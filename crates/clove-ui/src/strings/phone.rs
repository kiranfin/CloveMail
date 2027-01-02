//! Texts that only the phone shows.

use super::Text;

/// The first place of the dock.
pub const PHONE_START: Text = Text::new("Start", "Start");
/// The button that uncovers the side panel.
pub const OPEN_SIDE: Text = Text::new("Seitenleiste ausklappen", "Unfold side panel");
/// The button of the start page that opens the schemes.
pub const PHONE_LOOKS: Text = Text::new("Gestalten", "Design");
/// The button with three dots.
pub const PHONE_MORE: Text = Text::new("Mehr", "More");
/// Above the inbox, every address.
pub const PHONE_ALL: Text = Text::new("Alle", "All");
/// The first entry of the sheet behind "More".
pub const PHONE_PICK: Text = Text::new("Auswählen", "Select");
/// The button that ends picking.
pub const PHONE_DONE_PICKING: Text = Text::new("Fertig", "Done");
/// Beside the number of picked mails.
pub const PHONE_PICKED: Text = Text::new("ausgewählt", "selected");
/// After archiving.
pub const PHONE_ARCHIVED: Text = Text::new("Archiviert", "Archived");
/// After deleting.
pub const PHONE_TRASHED: Text = Text::new("In den Papierkorb", "Moved to trash");
/// After marking as read.
pub const PHONE_MARKED_READ: Text = Text::new("Als gelesen markiert", "Marked as read");
/// A part of the app that a later version brings.
pub const PHONE_NOT_YET: Text = Text::new(
    "Kommt in einer späteren Version.",
    "Comes in a later version.",
);
/// The button of the dock of the reader.
pub const PHONE_REMIND: Text = Text::new("Erinnern", "Remind me");
/// The mail before the shown one.
pub const PHONE_PREVIOUS: Text = Text::new("Vorige Mail", "Previous mail");
/// The mail after the shown one.
pub const PHONE_NEXT: Text = Text::new("Nächste Mail", "Next mail");
/// The heading of the important sentences.
pub const PHONE_GLANCE: Text = Text::new("Auf einen Blick", "At a glance");
/// Who a mail went to.
pub const PHONE_TO: Text = Text::new("An", "To");
/// Beside that button.
pub const PHONE_BLOCKED: Text = Text::new("Bilder blockiert", "Pictures blocked");
/// The button that loads the blocked pictures.
pub const PHONE_LOAD: Text = Text::new("Laden", "Load");
/// The line of the start page below the date.
pub const PHONE_MATTER: Text = Text::new(
    "Vier Sachen sind heute wichtig.",
    "Four things matter today.",
);
/// Below "Can wait".
pub const PHONE_WAITING: Text = Text::new("Du wartest auf Antwort", "Waiting for an answer");
/// The button that puts something off.
pub const PHONE_TOMORROW: Text = Text::new("Morgen", "Tomorrow");
/// Side panel: what was put off.
pub const PHONE_LATER: Text = Text::new("Morgen und später", "Tomorrow and later");
/// Search: the button that leaves.
pub const PHONE_CLOSE_SEARCH: Text = Text::new("Suche schließen", "Close search");
/// Search: one was found.
pub const PHONE_ONE_MAIL: Text = Text::new("Mail", "mail");
/// Search: how many were found.
pub const PHONE_MAILS: Text = Text::new("Mails", "mails");
/// While new mails are fetched.
pub const PHONE_FETCHING: Text = Text::new("Holt neue Mails ...", "Fetching new mail ...");
/// A list without anything in it.
pub const PHONE_EMPTY: Text = Text::new("Hier liegt nichts.", "Nothing here.");
/// The heading of the mails older than yesterday.
pub const PHONE_LAST_WEEK: Text = Text::new("Letzte Woche", "Last week");
