//! The section of the settings about the app itself.

use super::Text;

/// Section of the settings.
pub const SECTION_ABOUT: Text = Text::new("Über Clove Mail", "About Clove Mail");
/// Below its heading.
pub const ABOUT_NOTE: Text = Text::new(
    "Ein ruhiger Mailclient, bei dem deine Mails auf deinem PC bleiben.",
    "A calm mail client that keeps your mails on your PC.",
);
/// Who made it.
pub const MADE_BY: Text = Text::new("Entwickelt von kiranfin", "Made by kiranfin");
/// Under which license.
pub const MADE_BY_NOTE: Text = Text::new(
    "Frei nutzbar, aber nicht zum Verkauf: MIT-Lizenz mit Commons Clause.",
    "Free to use, not to sell: MIT license with the Commons Clause.",
);
/// Button that opens the page of the project.
pub const PROJECT: Text = Text::new("Auf GitHub ansehen", "View on GitHub");
/// The row of what the app is built from.
pub const LICENSES: Text = Text::new("Verwendete Software", "Software used");
/// Where that list is.
pub const LICENSES_NOTE: Text = Text::new(
    "Bibliotheken und Schriften mit ihren Lizenzen. Die Liste liegt auch neben dem installierten \
     Programm.",
    "Libraries and fonts with their licenses. The list also lies beside the installed program.",
);
/// Button that opens the list.
pub const SHOW_LICENSES: Text = Text::new("Lizenzen", "Licenses");
/// Heading above what changed in each version.
pub const CHANGES: Text = Text::new("Was sich geändert hat", "What changed");
