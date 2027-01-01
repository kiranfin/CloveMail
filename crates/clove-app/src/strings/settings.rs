//! The page of settings.

use super::Text;

/// Heading of the page.
pub const SETTINGS: Text = Text::new("Einstellungen", "Settings");
/// Entry of the "File" menu.
pub const SETTINGS_MENU: Text = Text::new("Einstellungen …", "Settings …");
/// Section of the settings.
pub const SECTION_READING: Text = Text::new("Lesen", "Reading");
/// Section of the settings.
pub const SECTION_WRITING: Text = Text::new("Schreiben", "Writing");
/// Section of the settings.
pub const SECTION_RULES: Text = Text::new("Regeln und Spam", "Rules and spam");
/// Section of the settings.
pub const SECTION_START: Text = Text::new("Startseite", "Start page");
/// Section of the settings.
pub const SECTION_LANGUAGE: Text = Text::new("Sprache und Bewegung", "Language and motion");

/// Below the heading of the addresses.
pub const ADDRESSES_NOTE: Text = Text::new(
    "Name, Farbe, Zeichen, Server und Unterschrift jeder Adresse.",
    "Name, color, sign, servers and signature of each address.",
);
/// Button of an address.
pub const EDIT: Text = Text::new("Bearbeiten", "Edit");

/// Below the heading of reading.
pub const READING_NOTE: Text = Text::new(
    "Was beim Lesen einer Mail erscheint.",
    "What shows when you read a mail.",
);
/// What the switch of "at a glance" does.
pub const GLANCE_NOTE: Text = Text::new(
    "Zeigt über längeren Mails bis zu drei wichtige Sätze daraus, Wort für Wort, und auf der \
     Startseite den wichtigsten. Feste Regeln auf diesem PC wählen sie aus, ohne KI.",
    "Shows up to three sentences of a longer mail above it, word for word, and the most \
     important one on the start page. Fixed rules on this PC choose them, without AI.",
);
/// The switch that loads pictures from the web without a click.
pub const AUTO_PICTURES: Text =
    Text::new("Bilder automatisch laden", "Load pictures automatically");
/// What that switch does.
pub const AUTO_PICTURES_NOTE: Text = Text::new(
    "Lädt Bilder von außen gleich beim Öffnen einer Mail. Der Absender kann dann sehen, wann \
     und von welcher IP-Adresse du sie geöffnet hast. Bei Spam bleiben sie blockiert.",
    "Loads pictures from outside as soon as a mail opens. The sender can then see when and from \
     which IP address you opened it. For spam they stay blocked.",
);
/// Below the heading of writing.
pub const WRITING_NOTE: Text = Text::new("Gilt für alle Adressen.", "Applies to every address.");
/// Note of the time to take a mail back.
pub const UNDO_NOTE: Text = Text::new(
    "So lange wartet eine Mail, bevor sie rausgeht.",
    "This long a mail waits before it goes out.",
);

/// Below the heading of rules and spam.
pub const RULES_SECTION_NOTE: Text = Text::new(
    "Regeln gelten je Adresse, der Spamfilter lernt für alle.",
    "Rules belong to an address, the spam filter learns for all.",
);
/// Button that shows the rules of an address.
pub const OPEN_RULES: Text = Text::new("Regeln öffnen", "Open rules");

/// Below the heading of the start page.
pub const START_NOTE: Text = Text::new(
    "Über diese Absender hast du selbst entschieden. Das zählt mehr als alles, was die Mail zeigt.",
    "You decided about these senders yourself. That counts more than anything a mail shows.",
);
/// While nothing was said about any sender.
pub const NO_SENDERS: Text = Text::new(
    "Noch kein Absender. „Immer wichtig“ und „Nie wichtig“ stehen auf der Startseite unter „Warum hier?“.",
    "No sender yet. \"Always important\" and \"Never important\" are on the start page under \"Why here?\".",
);
/// The senders cannot be read.
pub const SENDERS_UNREADABLE: Text = Text::new(
    "Die Absender konnten nicht gelesen werden.",
    "The senders could not be read.",
);
/// A sender could not be changed.
pub const SENDER_NOT_SAVED: Text = Text::new(
    "Die Änderung konnte nicht gespeichert werden.",
    "The change could not be saved.",
);
/// Button that forgets what was said about a sender.
pub const FORGET_SENDER: Text = Text::new("Entfernen", "Remove");

/// Below the heading of language and motion.
pub const LANGUAGE_NOTE: Text = Text::new(
    "Wie die App spricht und sich bewegt.",
    "How the app speaks and moves.",
);
/// Note of the motion switch.
pub const MOTION_NOTE: Text = Text::new(
    "Nichts gleitet, blendet oder klappt mehr. Bis du hier wählst, gilt die Einstellung von Windows.",
    "Nothing glides, fades or unfolds. Until you choose here, the setting of Windows holds.",
);
/// The offer while Windows uses high contrast.
pub const HIGH_CONTRAST: Text = Text::new(
    "Windows verwendet hohen Kontrast. Das Schema Schwarz ist hier am deutlichsten.",
    "Windows uses high contrast. The scheme Black is the clearest one here.",
);
/// Takes that offer.
pub const USE_BLACK: Text = Text::new("Schwarz verwenden", "Use Black");
/// Turns it down for good.
pub const NO_THANKS: Text = Text::new("Nein, danke", "No, thanks");
