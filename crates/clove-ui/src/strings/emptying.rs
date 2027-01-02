//! The texts of emptying the trash, by hand and by itself.

use super::Text;

/// Entry of the menu of the trash, button above its list and title of the question.
pub const EMPTY_TRASH: Text = Text::new("Papierkorb leeren", "Empty trash");
/// The button that does it.
pub const DELETE_FOR_GOOD: Text = Text::new("Endgültig löschen", "Delete for good");
/// Between the number of mails and the address.
pub const MAILS_OF: Text = Text::new("Mails von", "emails of");
/// The same for a single mail.
pub const MAIL_OF: Text = Text::new("Mail von", "email of");
/// After the address, for several mails.
pub const DELETED_MANY: Text = Text::new("werden endgültig gelöscht.", "will be deleted for good.");
/// After the address, for a single mail.
pub const DELETED_ONE: Text = Text::new("wird endgültig gelöscht.", "will be deleted for good.");
/// The second sentence of the question.
pub const NOT_UNDONE: Text = Text::new(
    "Das kann nicht rückgängig gemacht werden.",
    "This cannot be undone.",
);
/// Said when there is nothing to delete.
pub const TRASH_IS_EMPTY: Text = Text::new(
    "Der Papierkorb ist schon leer.",
    "The trash is empty already.",
);

/// Section of the settings.
pub const SECTION_TRASH: Text = Text::new("Papierkorb", "Trash");
/// Below its heading.
pub const TRASH_NOTE: Text = Text::new(
    "Der ganze Papierkorb kann sich nach einer Zeit von selbst leeren, endgültig. Das geschieht, \
     während Clove Mail läuft; was verpasst wurde, holt der nächste Start nach.",
    "The whole trash can be emptied by itself after a while, for good. This happens while Clove \
     Mail runs; what was missed is made up for at the next start.",
);
/// The switch of an address.
pub const AUTO_EMPTY: Text = Text::new("Automatisch leeren", "Empty automatically");
/// Before the number of the interval.
pub const EVERY: Text = Text::new("Alle", "Every");
/// Name of the field of the number, for screen readers.
pub const INTERVAL: Text = Text::new("Abstand", "Interval");
/// Unit of the interval.
pub const EVERY_DAYS: Text = Text::new("Tage", "days");
/// Unit of the interval.
pub const EVERY_WEEKS: Text = Text::new("Wochen", "weeks");
/// Button of an address.
pub const EMPTY_NOW: Text = Text::new("Jetzt leeren", "Empty now");
/// In front of the date of the next time.
pub const NEXT_TIME: Text = Text::new("Nächstes Mal am", "Next time on");
/// In place of a date that has come.
pub const NEXT_ROUND: Text = Text::new(
    "Nächstes Mal beim nächsten Abgleich",
    "Next time at the next sync",
);
/// While it is switched off.
pub const EMPTYING_OFF: Text = Text::new("Aus", "Off");
/// An address whose server has no trash, or was not asked yet.
pub const NO_TRASH: Text = Text::new("Noch kein Papierkorb bekannt", "No trash folder known yet");
/// Why it is off although it was switched on.
pub const EMPTYING_STOPPED: Text = Text::new(
    "Ausgeschaltet, weil jetzt ein anderer Ordner der Papierkorb ist.",
    "Switched off because another folder is the trash now.",
);
/// The same as a passing note, away from the settings.
pub const EMPTYING_STOPPED_NOTE: Text = Text::new(
    "Der Papierkorb wird nicht mehr von selbst geleert, weil es jetzt ein anderer Ordner ist.",
    "The trash is not emptied by itself any more because it is another folder now.",
);
/// Under a number that cannot be taken.
pub const INTERVAL_LIMITS: Text = Text::new("Von 1 Tag bis 52 Wochen.", "From 1 day to 52 weeks.");
/// The section cannot be filled.
pub const TRASH_UNREADABLE: Text = Text::new(
    "Die Einstellungen zum Papierkorb konnten nicht gelesen werden.",
    "The trash settings could not be read.",
);
