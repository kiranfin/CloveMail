//! The messages of Windows and their settings.

use super::Text;

/// Heading of a message without sender and subject.
pub const NEW_IMPORTANT_MAIL: Text = Text::new("Neue wichtige Mail", "New important mail");
/// The same for a mail that is not important.
pub const NEW_MAIL_TOLD: Text = Text::new("Neue Mail", "New mail");
/// After how many, when all of them are important.
pub const NEW_IMPORTANT_MAILS: Text = Text::new("neue wichtige Mails", "new important mails");
/// After how many, when not all of them are.
pub const NEW_MAILS_TOLD: Text = Text::new("neue Mails", "new mails");
/// After how many of them are important.
pub const OF_THEM_IMPORTANT: Text = Text::new("davon wichtig", "of them important");
/// Button of a message.
pub const TOLD_READ: Text = Text::new("Gelesen", "Read");

/// Section of the settings.
pub const SECTION_NOTIFY: Text = Text::new("Benachrichtigungen", "Notifications");
/// Below its heading.
pub const NOTIFY_NOTE: Text = Text::new(
    "Meldungen von Windows kommen nur, solange Clove Mail läuft. „Bitte nicht stören“ von Windows gilt auch hier.",
    "Windows messages only come while Clove Mail is running. \"Do not disturb\" of Windows applies here too.",
);
/// Which mails are told.
pub const NOTIFY_FOR: Text = Text::new("Neue Mails melden", "Tell of new mails");
/// Note of that choice.
pub const NOTIFY_FOR_NOTE: Text = Text::new(
    "Mehr als drei auf einmal werden eine Meldung.",
    "More than three at once become one message.",
);
/// Choice.
pub const NOTIFY_ALL: Text = Text::new("Alle", "All");
/// Choice.
pub const NOTIFY_IMPORTANT: Text = Text::new("Wichtige", "Important");
/// Choice.
pub const NOTIFY_NONE: Text = Text::new("Keine", "None");
/// Switch.
pub const HIDE_CONTENT: Text = Text::new("Inhalt verbergen", "Hide the content");
/// Its note.
pub const HIDE_CONTENT_NOTE: Text = Text::new(
    "Ohne Absender und Betreff. Windows hebt Meldungen im Infocenter auf und zeigt sie vielleicht auf dem Sperrbildschirm.",
    "No sender and subject. Windows keeps messages in its notification center and may show them on the lock screen.",
);
/// Note of the switch of an address.
pub const NOTIFY_ADDRESS_NOTE: Text =
    Text::new("Meldungen dieser Adresse", "Messages of this address");
/// Switch.
pub const QUIET_TIMES: Text = Text::new("Ruhezeiten", "Quiet times");
/// Its note.
pub const QUIET_NOTE: Text = Text::new(
    "In dieser Zeit kommt keine Meldung, auch nicht nachträglich. Ein Tag zählt, wenn sie an ihm beginnt.",
    "No message comes in this time, not later either. A day counts if the time begins on it.",
);
/// The days the quiet time begins on.
pub const QUIET_DAYS: Text = Text::new("Tage", "Days");
/// Beginning of the quiet time.
pub const QUIET_FROM: Text = Text::new("Von", "From");
/// End of the quiet time.
pub const QUIET_TO: Text = Text::new("Bis", "To");
/// Note of the end.
pub const QUIET_TO_NOTE: Text = Text::new(
    "Dieselbe Uhrzeit wie bei „Von“ heißt den ganzen Tag.",
    "The same time as \"From\" means the whole day.",
);
/// Said to a screen reader when one mail came and Windows shows no message.
pub const ARRIVED_ONE: Text = Text::new("Eine neue Mail", "One new mail");
/// After the number, when several came.
pub const ARRIVED_MANY: Text = Text::new("neue Mails", "new mails");
