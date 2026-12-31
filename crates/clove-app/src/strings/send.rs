//! The texts of sending: the button, the question before, the outbox and quitting.

use clove_core::compose::Failure;

use super::Text;

/// Toolbar button.
pub const SEND: Text = Text::new("Senden", "Send");
/// There is nobody to send to.
pub const NEEDS_RECIPIENT: Text = Text::new(
    "Die Mail braucht mindestens einen Empfänger.",
    "The mail needs at least one recipient.",
);
/// A recipient is no address.
pub const BAD_RECIPIENT: Text = Text::new(
    "Eine Empfängeradresse ist nicht vollständig.",
    "A recipient address is not complete.",
);
/// The address can receive only.
pub const NO_SENDING_SERVER: Text = Text::new(
    "Für diese Adresse ist kein Server zum Senden eingetragen.",
    "No server for sending is set for this address.",
);
/// The mail could not be put into the outbox.
pub const NOT_PREPARED: Text = Text::new(
    "Die Mail konnte nicht zum Senden vorbereitet werden.",
    "The mail could not be prepared for sending.",
);

/// Title of the question before sending.
pub const SEND_ANYWAY_TITLE: Text = Text::new("Trotzdem senden?", "Send anyway?");
/// A reason for that question.
pub const ASK_NO_SUBJECT: Text =
    Text::new("Die Mail hat keinen Betreff.", "The mail has no subject.");
/// A reason for that question.
pub const ASK_NO_FILE: Text = Text::new(
    "Der Text erwähnt einen Anhang, aber es ist keiner dabei.",
    "The text mentions an attachment, but there is none.",
);
/// Back to the composer.
pub const BACK: Text = Text::new("Zurück", "Back");

/// Before the seconds left.
pub const SENDS_IN: Text = Text::new("Wird gesendet in", "Sending in");
/// What a screen reader says while the seconds count down.
pub const SENDING_SOON: Text = Text::new(
    "Wird gleich gesendet. Rückgängig ist möglich.",
    "Sending shortly. It can be undone.",
);
/// The mail is on its way.
pub const SENDING: Text = Text::new("Wird gesendet …", "Sending …");
/// The server took it.
pub const SENT: Text = Text::new("Gesendet.", "Sent.");
/// Takes a waiting mail back.
pub const UNDO: Text = Text::new("Rückgängig", "Undo");
/// Undo came after the mail left.
pub const TOO_LATE: Text = Text::new(
    "Zu spät, die Mail wird schon gesendet.",
    "Too late, the mail is being sent already.",
);
/// Before the recipients a server did not take.
pub const SENT_WITHOUT: Text = Text::new("Gesendet. Nicht angenommen:", "Sent. Not accepted:");
/// A mail did not go out.
pub const NOT_SENT: Text = Text::new("Eine Mail wurde nicht gesendet.", "A mail was not sent.");
/// Waiting mails became drafts at the start.
pub const BACK_IN_DRAFTS: Text = Text::new(
    "Clove Mail wurde beendet, bevor alles gesendet war. Die Mail liegt bei den Entwürfen.",
    "Clove Mail was closed before everything was sent. The mail is in the drafts.",
);
/// Opens the page a toast speaks of.
pub const SHOW: Text = Text::new("Ansehen", "Show");

/// Entry of the side panel and heading of its page.
pub const OUTBOX: Text = Text::new("Ausgang", "Outbox");
/// The outbox page while there is nothing.
pub const OUTBOX_EMPTY: Text = Text::new("Nichts im Ausgang.", "Nothing in the outbox.");
/// The outbox cannot be read.
pub const OUTBOX_UNREADABLE: Text = Text::new(
    "Der Ausgang konnte nicht gelesen werden.",
    "The outbox could not be read.",
);
/// Before the time of the next try.
pub const TRIES_AGAIN: Text = Text::new(
    "Der Server ist nicht erreichbar. Neuer Versuch um",
    "The server cannot be reached. Next try at",
);
/// The line broke and the sent folder is being looked at.
pub const UNKNOWN_LOOKING: Text = Text::new(
    "Die Verbindung brach ab. Clove Mail sieht im Gesendet-Ordner nach, ob die Mail angekommen ist.",
    "The connection broke. Clove Mail looks in the sent folder whether the mail arrived.",
);
/// The line broke and the mail is not in the sent folder.
pub const UNKNOWN_ASK: Text = Text::new(
    "Die Verbindung brach ab, nachdem die Mail übergeben war. Im Gesendet-Ordner liegt sie nicht. \
     Sie kann trotzdem angekommen sein, sende sie nur noch einmal, wenn du das in Kauf nimmst.",
    "The connection broke after the mail was handed over. It is not in the sent folder. It may \
     have arrived all the same, so only send it again if you accept that.",
);
/// Sends a mail that waits, at once.
pub const SEND_NOW: Text = Text::new("Jetzt senden", "Send now");
/// Tries a mail again.
pub const AGAIN: Text = Text::new("Noch einmal", "Try again");
/// Takes a mail back into the composer.
pub const EDIT_MAIL: Text = Text::new("Bearbeiten", "Edit");

/// Title of the question before quitting.
pub const QUIT_TITLE: Text = Text::new("Noch nicht gesendet", "Not sent yet");
/// The question itself.
pub const QUIT_DETAIL: Text = Text::new(
    "Eine Mail wartet noch auf den Versand.",
    "A mail is still waiting to be sent.",
);
/// Keeps a waiting mail as a draft and quits.
pub const KEEP_AS_DRAFT: Text = Text::new("Als Entwurf behalten", "Keep as draft");
/// Title while quitting waits for the server.
pub const QUIT_SENDING_TITLE: Text = Text::new("Wird gesendet", "Sending");
/// What that waiting means.
pub const QUIT_SENDING_DETAIL: Text = Text::new(
    "Clove Mail wird beendet, sobald die Mail draußen ist. Beendest du vorher, kann offen \
     bleiben, ob sie angekommen ist.",
    "Clove Mail closes as soon as the mail is out. If you quit before, it may stay open whether \
     it arrived.",
);
/// Quits without waiting.
pub const QUIT_ANYWAY: Text = Text::new("Trotzdem beenden", "Quit anyway");
/// Does not quit after all.
pub const STAY_OPEN: Text = Text::new("Offen lassen", "Stay open");

/// Menu of how long a mail can be taken back.
pub const UNDO_MENU: Text = Text::new("Senden zurücknehmen", "Undo send");
/// No time to take a mail back.
pub const UNDO_OFF: Text = Text::new("Aus", "Off");
/// Five seconds to take a mail back.
pub const UNDO_FIVE: Text = Text::new("5 Sekunden", "5 seconds");
/// Ten seconds to take a mail back.
pub const UNDO_TEN: Text = Text::new("10 Sekunden", "10 seconds");
/// Thirty seconds to take a mail back.
pub const UNDO_THIRTY: Text = Text::new("30 Sekunden", "30 seconds");

/// Why a mail did not go out, and what to do about it.
#[must_use]
pub const fn failure(why: Failure) -> Text {
    match why {
        Failure::Refused => Text::new(
            "Der Server lehnt die Mail ab.",
            "The server refuses the mail.",
        ),
        Failure::Recipients => Text::new(
            "Der Server nimmt keinen der Empfänger an.",
            "The server accepts none of the recipients.",
        ),
        Failure::Login => Text::new(
            "Die Anmeldung wurde abgelehnt. Prüfe das Passwort in den Einstellungen der Adresse.",
            "The login was rejected. Check the password in the settings of the address.",
        ),
        Failure::TooLarge => Text::new(
            "Die Mail ist größer, als der Server annimmt.",
            "The mail is larger than the server takes.",
        ),
        Failure::Address => Text::new(
            "Der Server kann eine Adresse mit Umlauten vor dem @ nicht verarbeiten.",
            "The server cannot handle an address with umlauts before the @.",
        ),
        Failure::Insecure => Text::new(
            "Keine sichere Verbindung zum Server.",
            "No secure connection to the server.",
        ),
        Failure::Settings => Text::new(
            "Die Servereinstellungen zum Senden stimmen nicht.",
            "The server settings for sending are not right.",
        ),
        Failure::Unreachable => Text::new(
            "Der Server war auch nach mehreren Versuchen nicht erreichbar.",
            "The server could not be reached, not even after several tries.",
        ),
        Failure::Permission => Text::new(
            "Microsoft braucht deine Erlaubnis zum Senden. Wähle in den Einstellungen der Adresse \
             „Senden erlauben“ und versuche es noch einmal.",
            "Microsoft needs your permission to send. Choose \"Allow sending\" in the settings of \
             the address, then try again.",
        ),
    }
}
