//! The texts of the reader.

use super::Text;

/// While a mail is read or fetched.
pub const LOADING_MAIL: Text = Text::new("Mail wird geladen …", "Loading the mail …");
/// In place of a mail that cannot be shown.
pub const MAIL_FAILED: Text = Text::new("Mail nicht geladen", "Mail not loaded");
/// Why: no connection.
pub const MAIL_OFFLINE: Text = Text::new(
    "Der Server ist gerade nicht erreichbar.",
    "The server cannot be reached right now.",
);
/// Why: the login.
pub const MAIL_LOGIN: Text = Text::new(
    "Die Anmeldung klappt nicht. Prüfe das Passwort dieser Adresse.",
    "The login does not work. Check the password of this address.",
);
/// Why: the database.
pub const MAIL_UNREADABLE: Text = Text::new(
    "Die gespeicherten Mails lassen sich nicht lesen.",
    "The saved mail cannot be read.",
);
/// Why: not on the server any more.
pub const MAIL_GONE: Text = Text::new(
    "Die Mail ist auf dem Server nicht mehr zu finden.",
    "The mail is not on the server any more.",
);
/// Before the address a mail came to.
pub const MAIL_TO: Text = Text::new("An", "To");
/// After the number of further recipients.
pub const MORE_RECIPIENTS: Text = Text::new("weitere", "more");
/// The date of a mail of this day.
pub const TODAY: Text = Text::new("Heute", "Today");
/// Before the real host of a link whose address can be taken for another one.
pub const LINK_REALLY_LEADS: Text = Text::new("Achtung, führt zu", "Careful, leads to");
/// Above a mail with pictures on servers.
pub const PICTURES_BLOCKED: Text = Text::new(
    "Bilder von außen sind blockiert, damit der Absender nichts erfährt.",
    "Pictures from outside are blocked, so that the sender learns nothing.",
);
/// The click that fetches them.
pub const LOAD_PICTURES: Text = Text::new("Bilder laden", "Load pictures");
/// While they come.
pub const PICTURES_LOADING: Text = Text::new("Bilder werden geladen …", "Loading pictures …");
/// Afterwards, if some stayed away.
pub const PICTURES_MISSING: Text = Text::new(
    "Nicht alle Bilder konnten geladen werden.",
    "Not all pictures could be loaded.",
);
/// A mail without any words.
pub const NO_TEXT: Text = Text::new("Diese Mail hat keinen Text.", "This mail has no text.");
/// Shows a mail of a dark scheme on light paper.
pub const SHOW_LIGHT: Text = Text::new("Hell anzeigen", "Show light");
/// What that does.
pub const SHOW_LIGHT_HINT: Text = Text::new(
    "Diese Mail auf hellem Grund zeigen, wie sie gestaltet ist",
    "Show this mail on a light ground, as it was designed",
);
/// The way back from that.
pub const SHOW_DARK: Text = Text::new("Dunkel anzeigen", "Show dark");
/// What that does.
pub const SHOW_DARK_HINT: Text = Text::new(
    "Die Farben der Mail wieder abdunkeln",
    "Turn the colors of the mail dark again",
);
/// Below a mail of HTML.
pub const OPEN_ORIGINAL: Text = Text::new("Original im Browser öffnen", "Open original in browser");
/// What that does.
pub const OPEN_ORIGINAL_HINT: Text = Text::new(
    "Ohne Skripte und ohne Bilder von außen",
    "Without scripts and pictures from outside",
);
/// The file for the browser could not be written.
pub const ORIGINAL_FAILED: Text = Text::new(
    "Das Original konnte nicht geöffnet werden.",
    "The original could not be opened.",
);
/// Heading of the sentences above a mail.
pub const GLANCE: Text = Text::new("Auf einen Blick", "At a glance");
/// What those sentences are, said when the pointer is on the heading.
pub const GLANCE_HINT: Text = Text::new(
    "Sätze aus dieser Mail, nach festen Regeln ausgewählt. Es kann etwas fehlen.",
    "Sentences from this mail, chosen by fixed rules. Something may be missing.",
);
/// Before such a sentence.
pub const QUOTE_OPEN: Text = Text::new("„", "“");
/// Behind it.
pub const QUOTE_CLOSE: Text = Text::new("“", "”");
