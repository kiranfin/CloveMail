//! The texts about addresses: their dialog and what can go wrong there.

use clove_core::mail::{AddressColor, AddressSymbol};

use super::Text;

/// Menu entry and buttons that open the dialog.
pub const ADD_ADDRESS: Text = Text::new("Adresse hinzufügen …", "Add address …");
/// Button of the side panel.
pub const ADD_ADDRESS_HINT: Text = Text::new("Adresse hinzufügen", "Add address");
/// Title of the dialog for a saved address.
pub const EDIT_ADDRESS: Text = Text::new("Adresse bearbeiten", "Edit address");
/// Field.
pub const ADDRESS: Text = Text::new("E-Mail-Adresse", "Email address");
/// Field.
pub const PASSWORD: Text = Text::new("Passwort", "Password");
/// Below the empty password field of a saved address.
pub const PASSWORD_KEPT: Text = Text::new(
    "Leer lassen, um das gespeicherte zu behalten.",
    "Leave empty to keep the saved one.",
);
/// Field.
pub const NAME: Text = Text::new("Name", "Name");
/// Hint in the empty name field.
pub const NAME_HINT: Text = Text::new("z. B. Privat", "e.g. Private");
/// Row of the signs.
pub const SYMBOL: Text = Text::new("Zeichen", "Sign");
/// Row of the colors.
pub const COLOR: Text = Text::new("Farbe", "Color");
/// Folds the server fields.
pub const SERVER_SETTINGS: Text = Text::new("Server-Einstellungen", "Server settings");
/// Field.
pub const HOST: Text = Text::new("IMAP-Server", "IMAP server");
/// Field.
pub const PORT: Text = Text::new("Port", "Port");
/// Row of the choice between the two ways.
pub const SECURITY: Text = Text::new("Verschlüsselung", "Encryption");
/// Field.
pub const USER: Text = Text::new("Benutzername", "User name");

/// Folds what concerns writing.
pub const SENDER: Text = Text::new("Absender", "Sender");
/// Field.
pub const SENDER_NAME: Text = Text::new("Dein Name", "Your name");
/// Below it.
pub const SENDER_NAME_NOTE: Text = Text::new(
    "So sehen Empfänger dich neben der Adresse.",
    "Recipients see it beside the address.",
);
/// Field.
pub const SIGNATURE: Text = Text::new("Signatur", "Signature");
/// Field.
pub const ALIASES: Text = Text::new("Weitere Adressen", "Other addresses");
/// Below it.
pub const ALIASES_NOTE: Text = Text::new(
    "Aliase deiner eigenen Domain, mit Komma getrennt.",
    "Aliases of your own domain, separated by commas.",
);
/// The aliases field.
pub const WRONG_ALIAS: Text = Text::new(
    "Eine der weiteren Adressen ist keine vollständige E-Mail-Adresse.",
    "One of the other addresses is not a complete email address.",
);
/// Field.
pub const SMTP_HOST: Text = Text::new("SMTP-Server", "SMTP server");
/// Below it.
pub const SMTP_NOTE: Text = Text::new(
    "Ohne ihn kann von dieser Adresse nichts gesendet werden.",
    "Without it, nothing can be sent from this address.",
);
/// Field.
pub const SMTP_PORT: Text = Text::new("SMTP-Port", "SMTP port");
/// Row of the choice between the two ways.
pub const SMTP_SECURITY: Text = Text::new("SMTP-Verschlüsselung", "SMTP encryption");
/// Above what went wrong at the server for sending.
pub const SENDING_FAILED: Text = Text::new("Beim Versandserver:", "At the sending server:");
/// Connection test of the sending server.
pub const SEND_REJECTED: Text = Text::new(
    "Die Anmeldung wurde abgelehnt. Prüfe, ob das Konto das Senden über SMTP erlaubt.",
    "The login was rejected. Check whether the account allows sending over SMTP.",
);

/// Main button.
pub const SAVE: Text = Text::new("Speichern", "Save");
/// Main button when the server is asked first.
pub const CHECK_AND_SAVE: Text = Text::new("Prüfen und speichern", "Check and save");
/// Main button while the server is asked.
pub const CHECKING: Text = Text::new("Prüft …", "Checking …");
/// Button that leaves a dialog.
pub const CANCEL: Text = Text::new("Abbrechen", "Cancel");
/// Button that asks to remove.
pub const REMOVE_ADDRESS: Text = Text::new("Adresse entfernen …", "Remove address …");
/// Title of the question before removing.
pub const REMOVE_TITLE: Text = Text::new("Adresse entfernen?", "Remove address?");
/// What removing does.
pub const REMOVE_DETAIL: Text = Text::new(
    "Das Passwort und die auf diesem PC gespeicherten Mails werden gelöscht. Auf dem Server bleibt alles, wie es ist.",
    "The password and the mails saved on this PC are deleted. Nothing changes on the server.",
);
/// Button that removes.
pub const REMOVE: Text = Text::new("Entfernen", "Remove");

/// Heading of the help for GMX.
pub const GMX_HELP: Text = Text::new("IMAP bei GMX einschalten", "Switch IMAP on at GMX");
/// Heading of the help for Web.de.
pub const WEBDE_HELP: Text = Text::new("IMAP bei WEB.DE einschalten", "Switch IMAP on at WEB.DE");
/// What to do at GMX and Web.de.
pub const IMAP_HELP: Text = Text::new(
    "Melde dich im Browser an und erlaube in den E-Mail-Einstellungen unter POP3/IMAP den Zugriff. Mit Zwei-Faktor-Anmeldung brauchst du ein anwendungsspezifisches Passwort.",
    "Sign in with your browser and allow access in the mail settings under POP3/IMAP. With two factor sign in you need an application specific password.",
);
/// Heading of the help for Gmail.
pub const GMAIL_HELP: Text = Text::new(
    "Gmail braucht ein App-Passwort",
    "Gmail needs an app password",
);
/// What to do at Google.
pub const APP_PASSWORD_HELP: Text = Text::new(
    "Dein normales Passwort geht hier nicht. Schalte im Google-Konto die Bestätigung in zwei Schritten ein und erstelle unter \"App-Passwörter\" eines für Clove Mail.",
    "Your usual password does not work here. Turn on 2-Step Verification in your Google account and create one for Clove Mail under \"App passwords\".",
);
/// Heading of what went wrong.
pub const NOT_SAVED: Text = Text::new("Nicht gespeichert", "Not saved");
/// The address field.
pub const WRONG_ADDRESS: Text = Text::new(
    "Das ist keine vollständige E-Mail-Adresse.",
    "This is not a complete email address.",
);
/// The server field.
pub const WRONG_HOST: Text = Text::new(
    "Gib den Namen des Servers an, ohne Leerzeichen und ohne \"imaps://\".",
    "Enter the name of the server, without spaces and without \"imaps://\".",
);
/// The port field.
pub const WRONG_PORT: Text = Text::new(
    "Der Port ist eine Zahl von 1 bis 65535.",
    "The port is a number from 1 to 65535.",
);
/// The user field.
pub const WRONG_USER: Text = Text::new("Gib den Benutzernamen an.", "Enter the user name.");
/// The password field.
pub const NO_PASSWORD: Text = Text::new("Gib das Passwort ein.", "Enter the password.");
/// Another account has this address or login.
pub const ALREADY_ADDED: Text = Text::new(
    "Diese Adresse ist schon hinzugefügt.",
    "This address has been added already.",
);
/// Connection test.
pub const UNREACHABLE: Text = Text::new(
    "Der Server ist nicht erreichbar. Prüfe den Servernamen, den Port und deine Internetverbindung.",
    "The server cannot be reached. Check the server name, the port and your internet connection.",
);
/// Connection test.
pub const TIMEOUT: Text = Text::new(
    "Der Server antwortet nicht. Versuche es später noch einmal.",
    "The server does not answer. Try again later.",
);
/// Connection test.
pub const CERTIFICATE: Text = Text::new(
    "Das Zertifikat des Servers ist nicht vertrauenswürdig. Es wurde nichts gesendet. Prüfe den Servernamen.",
    "The certificate of the server is not trusted. Nothing was sent. Check the server name.",
);
/// Connection test.
pub const NO_ENCRYPTION: Text = Text::new(
    "Es kam keine verschlüsselte Verbindung zustande. Prüfe den Port und die Art der Verschlüsselung.",
    "No encrypted connection could be set up. Check the port and the kind of encryption.",
);
/// Connection test.
pub const REFUSED: Text = Text::new(
    "Der Server hat die Verbindung abgelehnt. Prüfe den Servernamen und den Port.",
    "The server refused the connection. Check the server name and the port.",
);
/// Connection test.
pub const REJECTED: Text = Text::new(
    "Die Anmeldung wurde abgelehnt. Prüfe Benutzername und Passwort und ob IMAP für das Konto eingeschaltet ist.",
    "The login was rejected. Check user name and password and whether IMAP is switched on for the account.",
);
/// Connection test.
pub const LOST: Text = Text::new(
    "Die Verbindung ist abgebrochen. Versuche es noch einmal.",
    "The connection broke off. Try again.",
);
/// The Credential Manager.
pub const VAULT_FAILED: Text = Text::new(
    "Windows konnte das Passwort nicht speichern, lesen oder löschen.",
    "Windows could not save, read or delete the password.",
);
/// The database.
pub const DATABASE_FAILED: Text = Text::new(
    "Die Datenbank konnte nicht geändert werden.",
    "The database could not be changed.",
);

/// Start page when the database is from a newer version.
pub const DATABASE_NEWER: Text = Text::new(
    "Die Daten stammen von einer neueren Version von Clove Mail. Installiere die neueste Version.",
    "The data is from a newer version of Clove Mail. Install the latest version.",
);
/// Start page when the database cannot be read.
pub const DATABASE_UNREADABLE: Text = Text::new(
    "Die Datenbank kann nicht gelesen werden. Sie bleibt unverändert.",
    "The database cannot be read. It is left as it is.",
);
/// Start page when the database is damaged.
pub const DATABASE_DAMAGED: Text = Text::new(
    "Die Datenbank ist beschädigt. Beim Neuaufbau bleiben Adressen, Regeln, Entwürfe und wartende Mails erhalten, die Mails kommen neu vom Server. Zurückgestellt und erledigt geht dabei verloren. Die alte Datei bleibt liegen. Öffne Clove Mail danach wieder.",
    "The database is damaged. Rebuilding it keeps addresses, rules, drafts and waiting mails, and the mail comes from the server again. What was put off or marked done is lost. The old file is kept. Open Clove Mail again afterwards.",
);
/// Start page when an older database could not be brought up to date.
pub const DATABASE_NOT_UPGRADED: Text = Text::new(
    "Die Datenbank ließ sich nicht auf diese Version bringen. Sie ist unverändert. Installiere die vorige Version wieder.",
    "The database could not be brought up to this version. It is unchanged. Install the previous version again.",
);
/// Button under a damaged database.
pub const REBUILD: Text = Text::new("Neu aufbauen und schließen", "Rebuild and close");
/// A second start on the same data.
pub const ALREADY_RUNNING: Text =
    Text::new("Clove Mail läuft schon", "Clove Mail is already running");
/// What to do then.
pub const ALREADY_RUNNING_DETAIL: Text = Text::new(
    "Wechsle zum offenen Fenster. Zweimal nebeneinander würden Mails doppelt gesendet.",
    "Switch to the open window. Two at once would send mail twice.",
);
/// Heading of the start page then.
pub const NO_DATABASE: Text = Text::new("Adressen nicht verfügbar", "Addresses not available");

/// The name of a sign.
#[must_use]
pub const fn symbol(symbol: AddressSymbol) -> Text {
    match symbol {
        AddressSymbol::Home => Text::new("Haus", "House"),
        AddressSymbol::Study => Text::new("Studium", "Study"),
        AddressSymbol::Code => Text::new("Code", "Code"),
        AddressSymbol::Work => Text::new("Koffer", "Suitcase"),
        AddressSymbol::Club => Text::new("Blatt", "Leaf"),
        AddressSymbol::Star => Text::new("Stern", "Star"),
        AddressSymbol::Folder => Text::new("Ordner", "Folder"),
    }
}

/// The name of a color of an address.
#[must_use]
pub const fn color_name(color: AddressColor) -> Text {
    match color {
        AddressColor::Blau => Text::new("Blau", "Blue"),
        AddressColor::Petrol => Text::new("Petrol", "Teal"),
        AddressColor::Moos => Text::new("Moos", "Moss"),
        AddressColor::Pflaume => Text::new("Pflaume", "Plum"),
        AddressColor::Koralle => Text::new("Koralle", "Coral"),
        AddressColor::Ocker => Text::new("Ocker", "Ochre"),
        AddressColor::Grau => Text::new("Grau", "Gray"),
    }
}
