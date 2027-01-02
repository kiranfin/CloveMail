//! Texts of the page that changes the look.

use clove_core::Accent;

use super::Text;

/// Below the heading of the page.
pub const DESIGN_NOTE: Text = Text::new("Alles ändert sich sofort.", "Everything changes at once.");
/// Before it, while the look is a mood of nobody and not saved.
pub const MIX_UNSAVED: Text = Text::new(
    "Eigene Mischung, noch nicht gespeichert.",
    "Your own mix, not saved yet.",
);
/// The tile of the saved mood, and what a changed mood is called.
pub const OWN_MOOD: Text = Text::new("Eigene Mischung", "Your own mix");
/// Takes back what was changed since the page was opened.
pub const DESIGN_BACK: Text = Text::new("Zurück", "Undo changes");
/// Keeps the look on screen as the own mood.
pub const SAVE_MOOD: Text = Text::new("Als eigene Stimmung speichern", "Save as my mood");
/// What the small pictures of the moods say.
pub const MOOD_SAMPLE: Text = Text::new("Guten Morgen", "Good morning");

/// A line of the page.
pub const LOOK_ACCENT: Text = Text::new("Akzent", "Accent");
/// A line of the page.
pub const LOOK_TYPEFACE: Text = Text::new("Schrift", "Typeface");
/// A line of the page.
pub const LOOK_ICONS: Text = Text::new("Symbole", "Icons");
/// A line of the page.
pub const LOOK_CORNERS: Text = Text::new("Ecken", "Corners");
/// A line of the page.
pub const LOOK_SCENE: Text = Text::new("Bild", "Picture");

/// The typefaces, in the order of `Typeface::ALL`.
pub const TYPEFACES: [Text; 3] = [
    Text::new("Klar", "Clear"),
    Text::new("Weich", "Soft"),
    Text::new("Buch", "Book"),
];
/// The icon styles, in the order of `IconStyle::ALL`.
pub const ICON_STYLES: [Text; 3] = [
    Text::new("Linie", "Line"),
    Text::new("Zweifarbig", "Duotone"),
    Text::new("Gefüllt", "Filled"),
];
/// The corners, in the order of `Corners::ALL`.
pub const CORNER_STYLES: [Text; 3] = [
    Text::new("Eckig", "Square"),
    Text::new("Weich", "Soft"),
    Text::new("Rund", "Round"),
];
/// The pictures: none, lake, forest, hills, town.
pub const SCENES: [Text; 5] = [
    Text::new("Aus", "Off"),
    Text::new("See", "Lake"),
    Text::new("Wald", "Forest"),
    Text::new("Hügel", "Hills"),
    Text::new("Stadt", "Town"),
];

/// Before the color code, where a color of one's own had to be made lighter or darker.
pub const ACCENT_MOVED: Text = Text::new(
    "Damit man sie sieht, nutzen Rahmen und Punkte",
    "So that it can be seen, outlines and dots use",
);

/// The name of an accent.
#[must_use]
pub const fn accent(accent: Accent) -> Text {
    match accent {
        Accent::Blau => Text::new("Blau", "Blue"),
        Accent::Petrol => Text::new("Petrol", "Teal"),
        Accent::Moos => Text::new("Moos", "Moss"),
        Accent::Pflaume => Text::new("Pflaume", "Plum"),
        Accent::Koralle => Text::new("Koralle", "Coral"),
        Accent::Ocker => Text::new("Ocker", "Ochre"),
        Accent::Custom(_) => Text::new("Eigene Farbe", "Your own color"),
    }
}
