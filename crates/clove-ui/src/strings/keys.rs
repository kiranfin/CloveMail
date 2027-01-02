//! The names of the keys and of what they do, where no menu or button says it already.

use super::Text;

/// Heading of the overview of all keys, and its menu entry.
pub const KEYS_TITLE: Text = Text::new("Tastenkürzel", "Keyboard shortcuts");
/// Heading of the keys that work everywhere.
pub const KEYS_ANYWHERE: Text = Text::new("Überall", "Anywhere");
/// Heading of the keys of the mail list.
pub const KEYS_LIST: Text = Text::new("Mailliste", "Mail list");
/// Heading of the keys of the side panel.
pub const KEYS_TREE: Text = Text::new("Adressen und Ordner", "Addresses and folders");
/// Heading of the keys of the start page.
pub const KEYS_START: Text = Text::new("Startseite", "Start page");
/// Heading of the keys of the drafts.
pub const KEYS_DRAFTS: Text = Text::new("Entwürfe", "Drafts");
/// Heading of the keys of the open mail.
pub const KEYS_READER: Text = Text::new("Geöffnete Mail", "Open mail");
/// Heading of the keys while a mail is written.
pub const KEYS_COMPOSER: Text = Text::new("Beim Schreiben", "While writing");

/// What a key does.
pub const KEY_UNDO: Text = Text::new("Letzte Aktion zurücknehmen", "Undo the last action");
/// What a key does.
pub const KEY_FETCH: Text = Text::new("Jetzt abrufen", "Fetch now");
/// What a key does.
pub const KEY_NEXT_AREA: Text = Text::new("Nächster Bereich", "Next area");
/// What a key does.
pub const KEY_PREVIOUS_AREA: Text = Text::new("Voriger Bereich", "Previous area");
/// What a key does.
pub const KEY_TAB: Text = Text::new("Nächstes und voriges Element", "Next and previous control");
/// What a key does.
pub const KEY_ADDRESSES: Text = Text::new("Erste bis achte Adresse", "First to eighth address");
/// What a key does.
pub const KEY_SIDEBAR: Text = Text::new("Seitenleiste ein- und ausklappen", "Fold the side panel");
/// What a key does.
pub const KEY_TAB_LEFT: Text = Text::new("Tab nach links schieben", "Move tab left");
/// What a key does.
pub const KEY_TAB_RIGHT: Text = Text::new("Tab nach rechts schieben", "Move tab right");
/// What a key does.
pub const KEY_SETTINGS: Text = Text::new("Einstellungen", "Settings");
/// What a key does.
pub const KEY_CLOSE_TAB: Text = Text::new("Entwurf schließen", "Close draft");
/// What Escape does.
pub const KEY_CLOSE: Text = Text::new("Schließen oder abbrechen", "Close or cancel");
/// What a key does.
pub const KEY_STEP: Text = Text::new("Bewegen", "Move");
/// What a key does.
pub const KEY_SCROLL: Text = Text::new("Blättern", "Scroll");
/// What a key does.
pub const KEY_TRASH: Text = Text::new("In den Papierkorb", "Move to the trash");
/// What a key does.
pub const KEY_SEEN: Text = Text::new("Gelesen oder ungelesen", "Read or unread");
/// What a key does.
pub const KEY_SPAM: Text = Text::new("Spam oder kein Spam", "Spam or not spam");
/// What a key does.
pub const KEY_MENU: Text = Text::new("Menü öffnen", "Open the menu");
/// What a key does.
pub const KEY_OPEN: Text = Text::new("Öffnen", "Open");

/// Name of a key.
pub const CTRL: Text = Text::new("Strg", "Ctrl");
/// Name of a key.
pub const SHIFT: Text = Text::new("Umschalt", "Shift");
/// Name of a key.
pub const ENTER: Text = Text::new("Eingabe", "Enter");
/// Name of a key.
pub const DEL: Text = Text::new("Entf", "Del");
/// Name of a key.
pub const SPACE: Text = Text::new("Leertaste", "Space");
/// Name of a key.
pub const HOME: Text = Text::new("Pos1", "Home");
/// Name of a key.
pub const END: Text = Text::new("Ende", "End");
/// Name of a key.
pub const PAGE_UP: Text = Text::new("Bild↑", "Page Up");
/// Name of a key.
pub const PAGE_DOWN: Text = Text::new("Bild↓", "Page Down");
/// Name of a key.
pub const MENU_KEY: Text = Text::new("Menütaste", "Menu key");

/// Button below a mail that lists where it leads.
pub const LINKS: Text = Text::new("Links", "Links");
/// What the button says about itself.
pub const LINKS_HINT: Text = Text::new(
    "Zeigt, wohin die Links dieser Mail führen",
    "Shows where the links of this mail lead",
);
/// After F5.
pub const FETCHING_NOW: Text = Text::new("Mails werden abgerufen …", "Fetching mail …");
/// Larger text in mails.
pub const KEY_MAIL_BIGGER: Text = Text::new("Text der Mails größer", "Larger text in mails");
/// Smaller text in mails.
pub const KEY_MAIL_SMALLER: Text = Text::new("Text der Mails kleiner", "Smaller text in mails");
/// The usual size again.
pub const KEY_MAIL_NORMAL: Text = Text::new("Text der Mails normal", "Usual text in mails");
/// The menu of the three.
pub const TEXT_SIZE: Text = Text::new("Textgröße der Mails", "Text size of mails");
