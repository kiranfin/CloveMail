//! The texts of a rule: its sentence, its dialog and the preview.

use super::Text;

/// First word of the sentence.
pub const WHEN: Text = Text::new("Wenn ", "If ");
/// Between the conditions and what is done.
pub const THEN: Text = Text::new(", dann ", ", then ");
/// Between two conditions or deeds.
pub const AND: Text = Text::new(" und ", " and ");
/// Between two conditions of which one is enough.
pub const OR: Text = Text::new(" oder ", " or ");

/// Part of a mail.
pub const PART_SENDER: Text = Text::new("Absender", "Sender");
/// Part of a mail.
pub const PART_RECIPIENT: Text = Text::new("Empfänger", "Recipient");
/// Part of a mail.
pub const PART_SUBJECT: Text = Text::new("Betreff", "Subject");
/// Part of a mail.
pub const PART_TEXT: Text = Text::new("Text", "Text");
/// Condition.
pub const KIND_LIST: Text = Text::new("Mailingliste", "Mailing list");
/// Condition.
pub const KIND_ATTACHMENT: Text = Text::new("Hat Anhang", "Has attachment");
/// Condition.
pub const KIND_LARGER: Text = Text::new("Größer als (MB)", "Larger than (MB)");
/// Condition.
pub const KIND_ONLY_ME: Text = Text::new("Nur an mich", "Only to me");
/// Condition.
pub const KIND_MANY: Text = Text::new("An viele", "To many");
/// Condition.
pub const KIND_KNOWN: Text = Text::new("Absender ist bekannt", "Sender is known");
/// How words stand.
pub const CONTAINS: Text = Text::new("enthält", "contains");
/// How words stand.
pub const IS: Text = Text::new("ist", "is");
/// How words stand.
pub const ENDS_WITH: Text = Text::new("endet mit", "ends with");
/// In the sentence, before the size.
pub const LARGER_THAN: Text = Text::new("größer als ", "larger than ");

/// Deed in the sentence, before the folder.
pub const DO_MOVE: Text = Text::new("verschiebe nach ", "move to ");
/// Deed in the sentence.
pub const DO_READ: Text = Text::new("markiere als gelesen", "mark as read");
/// Deed in the sentence.
pub const DO_STAR: Text = Text::new("markiere mit Stern", "mark with a star");
/// Deed in the sentence.
pub const DO_TRASH: Text = Text::new("verschiebe in den Papierkorb", "move to the trash");
/// Deed with a deadline in the sentence, before the number of days.
pub const DO_TRASH_AFTER: Text = Text::new(
    "verschiebe in den Papierkorb und lösche endgültig nach ",
    "move to the trash and delete for good after ",
);
/// Behind the number of days, for one.
pub const ONE_DAY: Text = Text::new(" Tag", " day");
/// Behind the number of days, for more.
pub const MANY_DAYS: Text = Text::new(" Tagen", " days");
/// Deed in the sentence.
pub const DO_STOP: Text = Text::new("keine weiteren Regeln", "no further rules");
/// Deed in the sentence.
pub const DO_IMPORTANT: Text = Text::new("zähle als wichtig", "count as important");
/// Deed in the sentence.
pub const DO_NOT_IMPORTANT: Text = Text::new("zähle als nicht wichtig", "count as not important");
/// A folder that is not known.
pub const SOME_FOLDER: Text = Text::new("einen Ordner", "a folder");

/// Choice of a deed.
pub const PICK_MOVE: Text = Text::new("Verschiebe nach", "Move to");
/// Choice of a deed.
pub const PICK_READ: Text = Text::new("Markiere als gelesen", "Mark as read");
/// Choice of a deed.
pub const PICK_STAR: Text = Text::new("Markiere mit Stern", "Mark with a star");
/// Choice of a deed.
pub const PICK_TRASH: Text = Text::new("In den Papierkorb", "Move to the trash");
/// Choice of a deed, followed by the field of the days.
pub const PICK_TRASH_AFTER: Text = Text::new(
    "In den Papierkorb und endgültig löschen nach",
    "To the trash and delete for good after",
);
/// Name of the field of the days, for screen readers.
pub const KEEP_DAYS_NAME: Text = Text::new("Tage", "Days");
/// Below a deed with a deadline.
pub const DEADLINE_NOTE: Text = Text::new(
    "Mails, die du vorher aus dem Papierkorb holst, bleiben. Wird der ganze Papierkorb früher \
     geleert, gehen sie mit.",
    "Mails you take out of the trash before then stay. If the whole trash is emptied earlier, \
     they go with it.",
);
/// Choice of a deed.
pub const PICK_IMPORTANT: Text = Text::new("Ist wichtig", "Is important");
/// Choice of a deed.
pub const PICK_NOT_IMPORTANT: Text = Text::new("Ist nicht wichtig", "Is not important");
/// Choice of a deed.
pub const PICK_STOP: Text = Text::new("Keine weiteren Regeln", "No further rules");

/// Headings of the dialog.
pub const EDIT_TITLE: Text = Text::new("Regel bearbeiten", "Edit rule");
/// Heading of the dialog for a rule made from a mail.
pub const FROM_MAIL: Text = Text::new("Regel aus dieser Mail", "Rule from this mail");
/// Before the choice of all or any.
pub const WHEN_LABEL: Text = Text::new("Wenn", "If");
/// Choice.
pub const MATCH_ALL: Text = Text::new("alle", "all");
/// Choice.
pub const MATCH_ANY: Text = Text::new("eine", "any");
/// After the choice.
pub const MATCH_AFTER: Text = Text::new("Bedingungen zutreffen:", "conditions fit:");
/// Before the deeds.
pub const THEN_LABEL: Text = Text::new("Dann", "Then");
/// Name of the field of a condition.
pub const CONDITION: Text = Text::new("Bedingung", "Condition");
/// Name of the choice of how words stand.
pub const COMPARE: Text = Text::new("Vergleich", "Comparison");
/// Name of the field of a condition.
pub const VALUE: Text = Text::new("Wert", "Value");
/// Name of the choice of a deed.
pub const DEED: Text = Text::new("Aktion", "Action");
/// Name of the choice of a folder.
pub const TARGET: Text = Text::new("Ordner", "Folder");
/// Button.
pub const ADD_CONDITION: Text = Text::new("Bedingung", "Condition");
/// Button.
pub const ADD_DEED: Text = Text::new("Aktion", "Action");
/// Name of a cross.
pub const REMOVE_LINE: Text = Text::new("Zeile entfernen", "Remove line");
/// Button.
pub const SAVE_RULE: Text = Text::new("Speichern", "Save");
/// Button.
pub const DELETE_RULE: Text = Text::new("Löschen", "Delete");
/// The same button after the first click.
pub const DELETE_SURELY: Text = Text::new("Wirklich löschen", "Really delete");
/// Button while it works.
pub const RULE_WORKING: Text = Text::new("Arbeitet …", "Working …");

/// Why a rule cannot be saved.
pub const NEEDS_CONDITION: Text = Text::new(
    "Die Regel braucht eine Bedingung.",
    "The rule needs a condition.",
);
/// Why a rule cannot be saved.
pub const NEEDS_VALUE: Text = Text::new("Ein Wert fehlt.", "A value is missing.");
/// Why a rule cannot be saved.
pub const NEEDS_SIZE: Text = Text::new("Gib die Größe als Zahl an.", "Give the size as a number.");
/// Why a rule cannot be saved.
pub const NEEDS_DAYS: Text = Text::new(
    "Gib die Tage als Zahl von 1 bis 365 an.",
    "Give the days as a number from 1 to 365.",
);
/// Why a rule cannot be saved.
pub const NEEDS_DEED: Text = Text::new(
    "Die Regel braucht eine Aktion.",
    "The rule needs an action.",
);
/// Why a rule cannot be saved.
pub const NEEDS_FOLDER: Text = Text::new("Wähle einen Ordner.", "Choose a folder.");

/// Before the preview is there.
pub const PREVIEW_HINT: Text = Text::new(
    "Die Vorschau erscheint, sobald die Regel vollständig ist.",
    "The preview shows once the rule is complete.",
);
/// While it is worked out.
pub const PREVIEW_RUNNING: Text =
    Text::new("Vorschau wird berechnet …", "Working out the preview …");
/// It could not be.
pub const PREVIEW_FAILED: Text = Text::new(
    "Die Vorschau ist nicht möglich.",
    "The preview is not possible.",
);
/// No mail fits.
pub const PREVIEW_NONE: Text = Text::new(
    "Vorschau: keine vorhandene Mail passt.",
    "Preview: no mail that is there fits.",
);
/// One mail fits.
pub const PREVIEW_ONE: Text = Text::new(
    "Vorschau: 1 vorhandene Mail passt",
    "Preview: 1 mail that is there fits",
);
/// Before the count of several.
pub const PREVIEW_MANY_BEFORE: Text = Text::new("Vorschau: ", "Preview: ");
/// After the count of several.
pub const PREVIEW_MANY_AFTER: Text =
    Text::new(" vorhandene Mails passen", " mails that are there fit");
/// Under the preview of a rule with a deadline, before the number of days.
pub const APPLIED_DELETES: Text = Text::new(
    "Angewendet, werden diese Mails endgültig gelöscht nach ",
    "Once applied, these mails are deleted for good after ",
);
/// After the count of mails a rule above moves.
pub const TAKEN: Text = Text::new(
    "davon verschiebt oder stoppt schon eine Regel weiter oben.",
    "already moved or stopped by a rule above.",
);
/// After the count of mails that could not be checked.
pub const NOT_LOADED: Text = Text::new(
    "nicht geprüft, weil der Inhalt nicht auf diesem PC ist.",
    "not checked, as the content is not on this PC.",
);
/// Where the listed mails are.
pub const IN_INBOX: Text = Text::new("Eingang", "Inbox");
/// Button, before the count.
pub const APPLY_BEFORE: Text = Text::new("Auf ", "Apply to ");
/// Button, after the count.
pub const APPLY_AFTER: Text = Text::new(" Mails anwenden", " mails");
/// Button for one mail.
pub const APPLY_ONE: Text = Text::new("Auf 1 Mail anwenden", "Apply to 1 mail");
/// What that button does.
pub const APPLY_HINT: Text = Text::new(
    "Speichert die Regel und wendet sie auf diese Mails an",
    "Saves the rule and applies it to these mails",
);

/// In the dialog for copying.
pub const COPY_NOTE: Text = Text::new(
    "Die Kopien sind ausgeschaltet, bis du sie dort einschaltest. Ordner werden nach Verwendung und Name zugeordnet.",
    "The copies are switched off until you switch them on there. Folders are matched by use and name.",
);
/// Button.
pub const COPY_NOW: Text = Text::new("Kopieren", "Copy");
/// It worked.
pub const COPIED: Text = Text::new(
    "Regeln kopiert. Sie sind dort noch ausgeschaltet.",
    "Rules copied. They are still switched off there.",
);
