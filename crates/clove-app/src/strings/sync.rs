//! The texts about fetching mail.

use super::Text;

/// Heading of the start page once there is an address.
pub const INBOXES: Text = Text::new("Posteingänge", "Inboxes");
/// Below the states of the addresses.
pub const NO_LIST_YET: Text = Text::new(
    "Diese Version holt deine Mails, zeigt sie aber noch nicht an.",
    "This version fetches your mail but does not show it yet.",
);
/// State of an address.
pub const WAITING: Text = Text::new("wartet", "waiting");
/// State of an address.
pub const CONNECTING: Text = Text::new("verbindet …", "connecting …");
/// State of an address, before how many of how many.
pub const FETCHING: Text = Text::new("lädt Mails", "loading mail");
/// Between the two numbers of the progress.
pub const OF: Text = Text::new("von", "of");
/// State of an address with an empty inbox.
pub const NO_MAILS: Text = Text::new("keine Mails im Posteingang", "no mail in the inbox");
/// State of an address with one mail.
pub const ONE_MAIL: Text = Text::new("1 Mail", "1 message");
/// After the number of mails.
pub const MAILS: Text = Text::new("Mails", "messages");
/// Why mail could not be fetched.
pub const SYNC_DATABASE: Text = Text::new(
    "Die Datenbank kann nicht beschrieben werden.",
    "The database cannot be written.",
);
/// Why mail could not be fetched.
pub const NO_SAVED_PASSWORD: Text = Text::new(
    "Kein Passwort gespeichert. Öffne die Adresse und gib es ein.",
    "No password saved. Open the address and enter it.",
);
/// After an error that is tried again.
pub const TRYING_AGAIN: Text = Text::new(
    "Clove Mail versucht es wieder.",
    "Clove Mail will try again.",
);
