//! Every text the user can read, in one place.

mod about;
mod account;
mod actions;
mod compose;
mod design;
mod emptying;
mod folders;
mod inbox;
mod keys;
mod microsoft;
mod moving;
mod notifications;
mod phone;
mod providers;
mod reader;
mod rule_editor;
mod rules;
mod search;
mod send;
mod settings;
mod snooze;
mod spam;
mod start;
mod sync;
mod text;
mod updates;
mod why;

pub use about::*;
pub use account::*;
pub use actions::*;
pub use compose::*;
pub use design::*;
pub use emptying::*;
pub use folders::*;
pub use inbox::*;
pub use keys::*;
pub use microsoft::*;
pub use moving::*;
pub use notifications::*;
pub use phone::*;
pub use providers::*;
pub use reader::*;
pub use rule_editor::*;
pub use rules::*;
pub use search::*;
pub use send::*;
pub use settings::*;
pub use snooze::*;
pub use spam::*;
pub use start::*;
pub use sync::*;
pub use text::*;
pub use updates::*;
pub use why::*;

/// Name of the app.
pub const APP_NAME: &str = "Clove Mail";

/// Window button.
pub const MINIMIZE: Text = Text::new("Minimieren", "Minimize");
/// Window button.
pub const MAXIMIZE: Text = Text::new("Maximieren", "Maximize");
/// Window button and the cross of dialogs.
pub const CLOSE: Text = Text::new("Schließen", "Close");

/// Field menu.
pub const CUT: Text = Text::new("Ausschneiden", "Cut");
/// Field menu.
pub const COPY: Text = Text::new("Kopieren", "Copy");
/// Field menu.
pub const PASTE: Text = Text::new("Einfügen", "Paste");
/// Field menu.
pub const SELECT_ALL: Text = Text::new("Alles auswählen", "Select all");

/// Slider of the color wheel.
pub const BRIGHTNESS: Text = Text::new("Helligkeit", "Brightness");
/// Field of the color wheel.
pub const COLOR_CODE: Text = Text::new("Farbcode", "Color code");

/// Menu of the title line.
pub const MENU_FILE: Text = Text::new("Datei", "File");
/// Menu of the title line.
pub const MENU_VIEW: Text = Text::new("Ansicht", "View");
/// Menu entry.
pub const QUIT: Text = Text::new("Beenden", "Exit");
/// Menu entry.
pub const SIDEBAR_NARROW: Text = Text::new("Seitenleiste einklappen", "Fold side panel");
/// Button of the folded side panel.
pub const SIDEBAR_WIDE: Text = Text::new("Seitenleiste ausklappen", "Unfold side panel");
/// Menu entry.
pub const REDUCE_MOTION: Text = Text::new("Weniger Bewegung", "Reduce motion");

/// Toolbar button and heading of its page: how the app looks.
pub const DESIGN: Text = Text::new("Gestalten", "Design");
/// A line of the design page.
pub const SCHEME: Text = Text::new("Farbschema", "Color scheme");
/// Submenu of languages.
pub const LANGUAGE: Text = Text::new("Sprache", "Language");
/// Language choice.
pub const LANGUAGE_SYSTEM: Text = Text::new("Wie Windows", "Same as Windows");
/// Language choice, in its own language.
pub const LANGUAGE_GERMAN: &str = "Deutsch";
/// Language choice, in its own language.
pub const LANGUAGE_ENGLISH: &str = "English";

/// Entry of the side panel.
pub const START: Text = Text::new("Start", "Start");
/// Heading of the side panel.
pub const ADDRESSES: Text = Text::new("Adressen", "Addresses");
/// Side panel and start page while there is no address.
pub const NO_ADDRESS: Text = Text::new("Noch keine Adresse", "No address yet");
/// Below the heading of the empty start page.
pub const NO_ADDRESS_DETAIL: Text = Text::new(
    "Füge deine erste Adresse hinzu. Es geht mit GMX, WEB.DE, Gmail und eigenen Domains.",
    "Add your first address. GMX, WEB.DE, Gmail and your own domains work.",
);

/// The settings file cannot be read; it is left as it is.
pub const SETTINGS_UNREADABLE: Text = Text::new(
    "Die Einstellungen konnten nicht gelesen werden. Es gelten die Standardwerte.",
    "The settings could not be read. The defaults apply.",
);
/// A change could not be written.
pub const SETTINGS_NOT_SAVED: Text = Text::new(
    "Die Einstellungen konnten nicht gespeichert werden.",
    "The settings could not be saved.",
);

/// The name of a mood.
#[must_use]
pub const fn mood(mood: clove_core::Mood) -> Text {
    use clove_core::Mood;
    match mood {
        Mood::Graphit => Text::new("Graphit", "Graphite"),
        Mood::Seeufer => Text::new("Seeufer", "Lakeside"),
        Mood::Waldhuette => Text::new("Waldhütte", "Forest cabin"),
        Mood::Lavendelfeld => Text::new("Lavendelfeld", "Lavender field"),
        Mood::Kaminabend => Text::new("Kaminabend", "Fireside"),
        Mood::Nachtzug => Text::new("Nachtzug", "Night train"),
    }
}

/// The name of a color scheme.
#[must_use]
pub const fn scheme(scheme: clove_core::ColorScheme) -> Text {
    use clove_core::ColorScheme as Scheme;
    match scheme {
        Scheme::Graphit => Text::new("Graphit", "Graphite"),
        Scheme::Aubergine => Text::new("Aubergine", "Aubergine"),
        Scheme::Hell => Text::new("Hell", "Light"),
        Scheme::Mitternacht => Text::new("Mitternacht", "Midnight"),
        Scheme::Wald => Text::new("Wald", "Forest"),
        Scheme::Espresso => Text::new("Espresso", "Espresso"),
        Scheme::Schwarz => Text::new("Schwarz", "Black"),
        Scheme::Sand => Text::new("Sand", "Sand"),
        Scheme::Nebel => Text::new("Nebel", "Mist"),
    }
}

/// In place of a picture from the web.
pub const PICTURE_BLOCKED: Text = Text::new("Bild blockiert", "Picture blocked");
/// What a screen reader calls a linked picture without words.
pub const PICTURE: Text = Text::new("Bild", "Picture");
/// What it calls the part of a mail that quotes another.
pub const MAIL_QUOTE: Text = Text::new("Zitat", "Quote");
/// Below a mail that could not be shown as a whole.
pub const MAIL_CUT: Text = Text::new(
    "Diese Mail wird nicht vollständig angezeigt.",
    "This mail is not shown as a whole.",
);
