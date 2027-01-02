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
/// The button to the next page of a form.
pub const PHONE_NEXT_STEP: Text = Text::new("Weiter", "Next");
/// For an address that needs the Microsoft login.
pub const PHONE_MICROSOFT_LATER: Text = Text::new(
    "Adressen von Microsoft kommen in einer späteren Version.",
    "Microsoft addresses come in a later version.",
);
/// The button that picks another provider.
pub const PHONE_CHANGE: Text = Text::new("Ändern", "Change");
/// The button in the password field.
pub const PHONE_SHOW_PASSWORD: Text = Text::new("Passwort zeigen", "Show password");
/// Below the password.
pub const PHONE_PASSWORD_SAFE: Text = Text::new(
    "Das Passwort bleibt verschlüsselt auf diesem Handy und geht nur an deinen Anbieter.",
    "The password stays encrypted on this phone and only goes to your provider.",
);
/// After the address, once it works.
pub const PHONE_SIGNED_IN: Text = Text::new("ist angemeldet.", "is signed in.");
/// The title of the last page of adding.
pub const PHONE_HOW_CALLED: Text = Text::new("Wie soll sie heißen?", "What should it be called?");
/// Below the name.
pub const PHONE_NAME_NOTE: Text =
    Text::new("Diesen Namen siehst nur du.", "Only you see this name.");
/// The title of the page of the servers.
pub const PHONE_SERVER: Text = Text::new("Server", "Server");
/// The server that mails come from.
pub const PHONE_RECEIVING: Text = Text::new("Empfangen", "Receiving");
/// The server that mails go to.
pub const PHONE_SENDING: Text = Text::new("Senden", "Sending");
/// In the sheet of an address.
pub const PHONE_CHANGE_PASSWORD: Text = Text::new("Passwort ändern", "Change password");
/// Before an address is removed.
pub const PHONE_REMOVE_DETAIL: Text = Text::new(
    "Das Passwort und die auf diesem Handy gespeicherten Mails werden gelöscht. Auf dem Server bleibt alles, wie es ist.",
    "The password and the mails saved on this phone are deleted. Nothing changes on the server.",
);
/// The password could not be kept.
pub const PHONE_VAULT_FAILED: Text = Text::new(
    "Android konnte das Passwort nicht speichern, lesen oder löschen.",
    "Android could not save, read or delete the password.",
);
/// There is no room left.
pub const PHONE_STORAGE_FULL: Text = Text::new(
    "Der Speicher ist voll. Gespeicherte Mails bleiben lesbar. Schaffe Platz auf dem Handy.",
    "The storage is full. Saved mail can still be read. Make room on the phone.",
);
/// The start page before the first address.
pub const PHONE_NO_ADDRESS: Text = Text::new("Noch keine Adresse", "No address yet");
/// Below that.
pub const PHONE_NO_ADDRESS_DETAIL: Text = Text::new(
    "Füge deine erste Adresse hinzu, dann holt Clove Mail ihre Mails.",
    "Add your first address, then Clove Mail fetches its mail.",
);
/// On the start page.
pub const PHONE_UNREAD_ONE: Text = Text::new("1 ungelesene Mail", "1 unread message");
/// On the start page, after the number.
pub const PHONE_UNREAD_MANY: Text = Text::new("ungelesene Mails", "unread messages");
/// On the start page.
pub const PHONE_ALL_READ: Text = Text::new("Alles gelesen.", "All read.");
/// The button of the start page.
pub const PHONE_TO_INBOX: Text = Text::new("Zum Posteingang", "To the inbox");
/// While the text of a mail is fetched.
pub const PHONE_LOADING: Text = Text::new("Wird geladen …", "Loading …");
/// The text of a mail could not be fetched.
pub const PHONE_NOT_LOADED: Text = Text::new("Mail nicht geladen", "Mail not loaded");
/// The mail was deleted meanwhile.
pub const PHONE_GONE: Text = Text::new(
    "Diese Mail gibt es nicht mehr.",
    "This mail is no longer there.",
);
/// Tries to fetch the text of a mail once more.
pub const PHONE_RETRY: Text = Text::new("Noch einmal", "Try again");
/// Above the target of a tapped link.
pub const PHONE_OPEN_LINK: Text = Text::new("Link öffnen?", "Open link?");
/// Follows the link.
pub const PHONE_IN_BROWSER: Text = Text::new("Im Browser öffnen", "Open in browser");
/// Why a link is warned about.
pub const PHONE_LINK_PRETENDS: Text = Text::new(
    "Der Link ist so geschrieben, dass er nach etwas anderem aussieht.",
    "The link is written to look like something else.",
);
/// The safe answer to a warning.
pub const PHONE_DONT_OPEN: Text = Text::new("Nicht öffnen", "Do not open");
/// Follows a link despite the warning.
pub const PHONE_OPEN_ANYWAY: Text = Text::new("Trotzdem öffnen", "Open anyway");
/// The sheet of a paragraph a finger rests on.
pub const PHONE_PARAGRAPH: Text = Text::new("Absatz", "Paragraph");
/// Hands text to another app.
pub const PHONE_SHARE: Text = Text::new("Teilen", "Share");
/// After copying.
pub const PHONE_COPIED: Text = Text::new("Kopiert.", "Copied.");
/// Copies the whole text of a mail.
pub const PHONE_COPY_MAIL: Text = Text::new("Text kopieren", "Copy text");
/// Hands the whole text of a mail to another app.
pub const PHONE_SHARE_MAIL: Text = Text::new("Text teilen", "Share text");
/// The sheet of a file that is not opened.
pub const PHONE_FILE: Text = Text::new("Datei", "File");
/// Saves a file.
pub const PHONE_SAVE: Text = Text::new("Speichern", "Save");
