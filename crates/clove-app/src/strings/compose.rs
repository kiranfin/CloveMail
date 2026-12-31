//! The texts of writing mails and of drafts.

use super::Text;

/// Toolbar button.
pub const NEW_MAIL: Text = Text::new("Neue Mail", "New mail");
/// Keys of a new mail.
pub const NEW_MAIL_KEYS: Text = Text::new("Strg+N", "Ctrl+N");
/// Why there is no new mail yet.
pub const ADD_ADDRESS_FIRST: Text =
    Text::new("Erst eine Adresse hinzufügen", "Add an address first");
/// Tab of a mail without a subject.
pub const NEW_MESSAGE: Text = Text::new("Neue Nachricht", "New message");
/// The cross of a tab.
pub const CLOSE_TAB: Text = Text::new("Entwurf schließen (Strg+W)", "Close draft (Ctrl+W)");

/// Line of the composer: which address sends.
pub const FROM: Text = Text::new("Von", "From");
/// Line of the composer.
pub const TO: Text = Text::new("An", "To");
/// Line of the composer.
pub const CC: &str = "Cc";
/// Line of the composer.
pub const BCC: &str = "Bcc";
/// The Cc line, as a screen reader names it.
pub const CC_LABEL: Text = Text::new(CC, CC);
/// The Bcc line, as a screen reader names it.
pub const BCC_LABEL: Text = Text::new(BCC, BCC);
/// The cross of a recipient.
pub const REMOVE_RECIPIENT: Text = Text::new("Empfänger entfernen", "Remove recipient");
/// The cross of a suggestion.
pub const FORGET_SUGGESTION: Text = Text::new(
    "Nicht mehr vorschlagen (Umschalt+Entf)",
    "Do not suggest again (Shift+Delete)",
);
/// Shows the lines for copies.
pub const SHOW_COPIES: Text = Text::new("Cc und Bcc", "Cc and Bcc");
/// Line of the composer.
pub const SUBJECT: Text = Text::new("Betreff", "Subject");
/// The empty text of a mail.
pub const TEXT_HINT: Text = Text::new("Deine Nachricht", "Your message");

/// Format bar.
pub const BOLD: Text = Text::new("Fett", "Bold");
/// Format bar.
pub const ITALIC: Text = Text::new("Kursiv", "Italic");
/// Format bar.
pub const LIST: Text = Text::new("Liste", "List");
/// Format bar.
pub const LINK: Text = Text::new("Link", "Link");
/// Format bar.
pub const QUOTE: Text = Text::new("Zitat", "Quote");
/// Format bar: shows the mail as it is read.
pub const PREVIEW: Text = Text::new("Vorschau", "Preview");
/// Preview of a mail without text.
pub const PREVIEW_EMPTY: Text = Text::new("Noch kein Text.", "No text yet.");

/// Before the time of the last save.
pub const SAVED_AT: Text = Text::new("Entwurf gespeichert um", "Draft saved at");
/// The draft cannot be written.
pub const DRAFT_NOT_SAVED: Text = Text::new(
    "Der Entwurf konnte nicht gespeichert werden.",
    "The draft could not be saved.",
);
/// The upload of the draft failed.
pub const DRAFT_ONLY_HERE: Text = Text::new(
    "Nur auf diesem PC, nicht auf dem Server",
    "Only on this PC, not on the server",
);
/// The server's copy was changed by another program.
pub const DRAFT_KEPT_BOTH: Text = Text::new(
    "Der Entwurf wurde woanders geändert. Beide Fassungen bleiben erhalten.",
    "The draft was changed elsewhere. Both versions are kept.",
);

/// Toolbar, list and dialog button.
pub const DISCARD: Text = Text::new("Verwerfen", "Discard");
/// Title of the question before a draft is thrown away.
pub const DISCARD_TITLE: Text = Text::new("Entwurf verwerfen?", "Discard draft?");
/// The question itself.
pub const DISCARD_DETAIL: Text = Text::new(
    "Er wird hier und auf dem Server gelöscht und lässt sich nicht zurückholen.",
    "It is deleted here and on the server and cannot be brought back.",
);
/// The way out of the question.
pub const KEEP: Text = Text::new("Behalten", "Keep");
/// A draft could not be thrown away.
pub const DISCARD_FAILED: Text = Text::new(
    "Der Entwurf konnte nicht verworfen werden.",
    "The draft could not be discarded.",
);

/// Entry of the side panel and heading of its page.
pub const DRAFTS: Text = Text::new("Entwürfe", "Drafts");
/// The drafts page while there is none.
pub const NO_DRAFTS: Text = Text::new("Keine Entwürfe.", "No drafts.");
/// The drafts cannot be read.
pub const DRAFTS_UNREADABLE: Text = Text::new(
    "Die Entwürfe konnten nicht gelesen werden.",
    "The drafts could not be read.",
);
/// Opens the draft that is previewed.
pub const CONTINUE_WRITING: Text = Text::new("Weiterschreiben", "Continue writing");
/// The preview while no draft is picked.
pub const PICK_A_DRAFT: Text = Text::new("Wähle einen Entwurf", "Pick a draft");
/// The foot of a list with one draft.
pub const ONE_DRAFT: Text = Text::new("1 Entwurf", "1 draft");
/// The foot of the list, behind the number.
pub const DRAFT_COUNT: Text = Text::new("Entwürfe", "drafts");
/// A draft without a recipient.
pub const NO_RECIPIENT: Text = Text::new("Ohne Empfänger", "No recipient");

/// Toolbar button.
pub const REPLY: Text = Text::new("Antworten", "Reply");
/// Keys of a reply.
pub const REPLY_KEYS: Text = Text::new("Strg+R", "Ctrl+R");
/// Toolbar button.
pub const REPLY_ALL: Text = Text::new("Allen antworten", "Reply to all");
/// Keys of a reply to all.
pub const REPLY_ALL_KEYS: Text = Text::new("Strg+Umschalt+R", "Ctrl+Shift+R");
/// Toolbar button.
pub const FORWARD: Text = Text::new("Weiterleiten", "Forward");
/// Keys of forwarding.
pub const FORWARD_KEYS: Text = Text::new("Strg+Umschalt+F", "Ctrl+Shift+F");
/// Above a quote, before the date.
pub const QUOTE_DATE: Text = Text::new("Am", "On");
/// Above a quote, between the date and who wrote it.
pub const QUOTE_WROTE: Text = Text::new("schrieb", "wrote");
/// Above a forwarded mail.
pub const FORWARDED: Text = Text::new("Weitergeleitete Nachricht:", "Forwarded message:");
/// Line above a forwarded mail.
pub const DATE: Text = Text::new("Datum", "Date");
/// Takes the quote out of an answer.
pub const REMOVE_QUOTE: Text = Text::new("Zitat entfernen", "Remove quote");

/// Toolbar button.
pub const ATTACH: Text = Text::new("Anhängen", "Attach");
/// The cross of a file.
pub const REMOVE_FILE: Text = Text::new("Anhang entfernen", "Remove attachment");
/// Before the name of a file that could not be attached.
pub const NOT_ATTACHED: Text =
    Text::new("Konnte nicht angehängt werden:", "Could not be attached:");
/// Before the name of a file that is far too large.
pub const FAR_TOO_LARGE: Text = Text::new(
    "Nicht angehängt, weil größer als 100 MB:",
    "Not attached, as it is larger than 100 MB:",
);
/// Before the size the server takes at most.
pub const OVER_LIMIT: Text = Text::new(
    "Diese Mail ist größer, als dein Server annimmt. Höchstens:",
    "This mail is larger than your server takes. At most:",
);
/// The mail is large and the server has not said what it takes.
pub const LARGE_MAIL: Text = Text::new(
    "Mails über 25 MB nehmen viele Server nicht an.",
    "Many servers do not take mails over 25 MB.",
);
/// Name of a pasted picture, before its ending.
pub const PASTED_PICTURE: Text = Text::new("Bild", "Picture");
/// Menu entry.
pub const FORWARD_AS_FILE: Text = Text::new("Als Anhang weiterleiten", "Forward as attachment");
/// Name of an attached mail without a subject.
pub const ATTACHED_MAIL: Text = Text::new("Nachricht", "Message");

/// Title of the question before a draft of another program is opened.
pub const AS_TEXT_TITLE: Text = Text::new("Als Text öffnen?", "Open as text?");
/// The question itself.
pub const AS_TEXT_DETAIL: Text = Text::new(
    "Der Entwurf wurde woanders mit Formatierung geschrieben. Änderst du ihn hier, bleibt nur \
     der Text, und die Fassung auf dem Server wird ersetzt.",
    "The draft was written elsewhere with formatting. If you change it here, only the text \
     remains, and the version on the server is replaced.",
);
/// Takes the draft over.
pub const AS_TEXT: Text = Text::new("Als Text öffnen", "Open as text");
/// Leaves it as it is.
pub const CANCEL_OPEN: Text = Text::new("Abbrechen", "Cancel");
