//! The texts of the inbox.

use super::Text;

/// Entry of the side panel and heading of the list.
pub const INBOX: Text = Text::new("Posteingang", "Inbox");
/// Beside the heading while no address is picked.
pub const ALL_ADDRESSES: Text = Text::new("Alle Adressen", "All addresses");
/// In place of the list while it is read.
pub const LOADING_MAILS: Text = Text::new("Mails werden geladen …", "Loading mail …");
/// In place of an empty list.
pub const INBOX_EMPTY: Text = Text::new("Keine Mails", "No mail");
/// Below it.
pub const INBOX_EMPTY_DETAIL: Text = Text::new(
    "Neue Mails erscheinen hier von selbst.",
    "New mail shows up here by itself.",
);
/// In place of the list when the mails cannot be read.
pub const INBOX_FAILED: Text = Text::new(
    "Die Mails konnten nicht gelesen werden.",
    "The mail could not be read.",
);
/// In place of the list when nothing could be fetched.
pub const FETCH_FAILED: Text = Text::new("Mails nicht abgerufen", "Mail not fetched");
/// Button.
pub const TRY_AGAIN: Text = Text::new("Erneut versuchen", "Try again");
/// A row without a sender.
pub const NO_SENDER: Text = Text::new("(ohne Absender)", "(no sender)");
/// A row without a subject.
pub const NO_SUBJECT: Text = Text::new("(kein Betreff)", "(no subject)");
/// Said for a row that is not read yet.
pub const UNREAD: Text = Text::new("Ungelesen", "Unread");
/// The day before today.
pub const YESTERDAY: Text = Text::new("Gestern", "Yesterday");
/// After the number of unread mails.
pub const UNREAD_COUNT: Text = Text::new("ungelesen", "unread");
/// Beside the list while no mail is picked.
pub const PICK_A_MAIL: Text = Text::new("Keine Mail ausgewählt", "No mail selected");
/// Beside the list once one is picked, until there is a reader.
pub const NO_READER_YET: Text = Text::new(
    "Diese Version zeigt den Inhalt von Mails noch nicht an.",
    "This version does not show what mails say yet.",
);
/// Entry of the menu of an address.
pub const ADDRESS_SETTINGS: Text = Text::new("Adresse bearbeiten …", "Edit address …");
/// Submenu of all addresses.
pub const ADDRESS_SETTINGS_MENU: Text = Text::new("Adresse bearbeiten", "Edit address");

/// The months as they stand in a short date.
pub const MONTHS: [Text; 12] = [
    Text::new("Jan.", "Jan"),
    Text::new("Feb.", "Feb"),
    Text::new("März", "Mar"),
    Text::new("Apr.", "Apr"),
    Text::new("Mai", "May"),
    Text::new("Juni", "Jun"),
    Text::new("Juli", "Jul"),
    Text::new("Aug.", "Aug"),
    Text::new("Sept.", "Sep"),
    Text::new("Okt.", "Oct"),
    Text::new("Nov.", "Nov"),
    Text::new("Dez.", "Dec"),
];
/// Between the day and the name of the month.
pub const AFTER_DAY: Text = Text::new(".", "");
/// Between the numbers of a date.
pub const DATE_SIGN: Text = Text::new(".", "/");
