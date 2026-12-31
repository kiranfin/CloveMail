//! The texts of the rules page of an address.

use super::Text;

/// Said for the star of a mail.
pub const STARRED: Text = Text::new("Mit Stern", "Starred");
/// Heading of the page and entry of menus.
pub const RULES: Text = Text::new("Regeln", "Rules");
/// Keys that open the page.
pub const RULES_KEYS: Text = Text::new("Strg+Umschalt+E", "Ctrl+Shift+E");
/// Behind the name of the address.
pub const RULES_ORDER: Text = Text::new(
    "sie laufen von oben nach unten",
    "they run from top to bottom",
);
/// What has to be known about where rules run.
pub const RULES_NOTE: Text = Text::new(
    "Regeln laufen nur, solange Clove Mail offen ist. Für Mails, die auch auf dem Handy sortiert sein sollen, sind die Filter deines Anbieters besser.",
    "Rules only run while Clove Mail is open. For mails that should be sorted on your phone too, the filters of your provider are better.",
);
/// Button.
pub const NEW_RULE: Text = Text::new("Neue Regel", "New rule");
/// Button and heading of its dialog.
pub const COPY_RULES: Text = Text::new("Auf andere Adressen kopieren", "Copy to other addresses");
/// Button of a rule.
pub const EDIT_RULE: Text = Text::new("Bearbeiten", "Edit");
/// Name of the switch of a rule.
pub const RULE_ON: Text = Text::new("Regel eingeschaltet", "Rule switched on");
/// Name of an arrow of a rule.
pub const RULE_EARLIER: Text = Text::new("Früher ausführen", "Run earlier");
/// Name of an arrow of a rule.
pub const RULE_LATER: Text = Text::new("Später ausführen", "Run later");
/// Below a rule whose folder went, before its name.
pub const PAUSED_BEFORE: Text = Text::new("Angehalten: den Ordner ", "Paused: the folder ");
/// Below a rule whose folder went, after its name.
pub const PAUSED_AFTER: Text = Text::new(" gibt es nicht mehr.", " does not exist any more.");
/// The same where the name is not known.
pub const PAUSED: Text = Text::new(
    "Angehalten: den Zielordner gibt es nicht mehr.",
    "Paused: the target folder does not exist any more.",
);
/// In place of the list.
pub const NO_RULES: Text = Text::new("Noch keine Regeln", "No rules yet");
/// Below it.
pub const NO_RULES_DETAIL: Text = Text::new(
    "Lege eine an, oder wähle bei einer Mail „Regel aus dieser Mail“.",
    "Make one, or choose “Rule from this mail” on a mail.",
);
/// While the rules are read.
pub const RULES_LOADING: Text = Text::new("Regeln werden geladen …", "Loading rules …");
/// They cannot be read.
pub const RULES_FAILED: Text = Text::new(
    "Die Regeln konnten nicht gelesen werden.",
    "The rules could not be read.",
);
/// A change could not be written.
pub const RULE_NOT_SAVED: Text = Text::new(
    "Die Regel konnte nicht gespeichert werden.",
    "The rule could not be saved.",
);

/// Heading of the log.
pub const LAST_RUN: Text = Text::new("Zuletzt gelaufen", "Last run");
/// In place of an empty log.
pub const NEVER_RUN: Text = Text::new(
    "In den letzten 30 Tagen haben die Regeln nichts getan.",
    "The rules did nothing in the last 30 days.",
);
/// In place of the subject of a mail that is not here any more.
pub const MAIL_NOT_HERE: Text = Text::new(
    "Eine Mail, die nicht mehr da ist",
    "A mail that is not here any more",
);
/// In the log, before the folder a mail went to.
pub const DID_MOVE_BEFORE: Text = Text::new("nach ", "moved to ");
/// In the log, after it.
pub const DID_MOVE_AFTER: Text = Text::new(" verschoben", "");
/// In the log.
pub const DID_READ: Text = Text::new("als gelesen markiert", "marked as read");
/// What a rule did.
pub const DID_IMPORTANT: Text = Text::new("als wichtig eingestuft", "counted as important");
/// What a rule did.
pub const DID_NOT_IMPORTANT: Text =
    Text::new("als nicht wichtig eingestuft", "counted as not important");
/// In the log.
pub const DID_STAR: Text = Text::new("mit Stern markiert", "marked with a star");
/// In the log.
pub const DID_TRASH: Text = Text::new("in den Papierkorb verschoben", "moved to the trash");
/// In the log, before the days of a deadline.
pub const DID_TRASH_BEFORE: Text = Text::new(
    "in den Papierkorb verschoben, wird gelöscht nach ",
    "moved to the trash, deleted after ",
);
/// In front of the number of a rule.
pub const RULE_NUMBER: Text = Text::new("Regel", "Rule");
/// The number of a rule that is gone.
pub const RULE_GONE: Text = Text::new("Gelöschte Regel", "Deleted rule");
