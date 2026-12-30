//! Texts of the start page.

use super::Text;

/// Greeting until late morning.
pub const GOOD_MORNING: Text = Text::new("Guten Morgen", "Good morning");
/// Greeting during the day.
pub const GOOD_DAY: Text = Text::new("Guten Tag", "Good afternoon");
/// Greeting in the evening and at night.
pub const GOOD_EVENING: Text = Text::new("Guten Abend", "Good evening");
/// The days of the week, from Monday.
pub const WEEKDAYS: [Text; 7] = [
    Text::new("Montag", "Monday"),
    Text::new("Dienstag", "Tuesday"),
    Text::new("Mittwoch", "Wednesday"),
    Text::new("Donnerstag", "Thursday"),
    Text::new("Freitag", "Friday"),
    Text::new("Samstag", "Saturday"),
    Text::new("Sonntag", "Sunday"),
];
/// The months written out.
pub const LONG_MONTHS: [Text; 12] = [
    Text::new("Januar", "January"),
    Text::new("Februar", "February"),
    Text::new("März", "March"),
    Text::new("April", "April"),
    Text::new("Mai", "May"),
    Text::new("Juni", "June"),
    Text::new("Juli", "July"),
    Text::new("August", "August"),
    Text::new("September", "September"),
    Text::new("Oktober", "October"),
    Text::new("November", "November"),
    Text::new("Dezember", "December"),
];
/// Small counts as words, from one.
pub const COUNTS: [Text; 12] = [
    Text::new("Eine", "One"),
    Text::new("Zwei", "Two"),
    Text::new("Drei", "Three"),
    Text::new("Vier", "Four"),
    Text::new("Fünf", "Five"),
    Text::new("Sechs", "Six"),
    Text::new("Sieben", "Seven"),
    Text::new("Acht", "Eight"),
    Text::new("Neun", "Nine"),
    Text::new("Zehn", "Ten"),
    Text::new("Elf", "Eleven"),
    Text::new("Zwölf", "Twelve"),
];
/// After the count of one important mail.
pub const ONE_MATTERS: Text = Text::new("Sache ist heute wichtig.", "thing matters today.");
/// After the count of several.
pub const MANY_MATTER: Text = Text::new("Sachen sind heute wichtig.", "things matter today.");
/// Ends the sentence while other mails are new.
pub const REST_CAN_WAIT: Text = Text::new("Der Rest kann warten.", "The rest can wait.");

/// Nothing important is open.
pub const NOTHING_WAITS: Text = Text::new(
    "Heute wartet nichts auf dich.",
    "Nothing is waiting for you today.",
);
/// Below it while other mails are new.
pub const NEW_AT_THE_RIGHT: Text = Text::new(
    "Was neu ist und warten kann, steht rechts.",
    "What is new and can wait is on the right.",
);
/// Below it while nothing else is new.
pub const NOTHING_NEW: Text = Text::new("Es ist auch nichts Neues da.", "Nothing new either.");
/// The first sync of an address is under way.
pub const FIRST_FETCH: Text = Text::new("Deine Mails werden geholt.", "Fetching your mail.");
/// The start page is being read.
pub const LOOKING: Text = Text::new("Sieht nach, was wichtig ist", "Looking for what matters");
/// The database could not be read for the start page.
pub const START_FAILED: Text = Text::new(
    "Die Startseite konnte nicht gelesen werden",
    "The start page could not be read",
);
/// Before the time of the last successful fetch.
pub const AS_OF: Text = Text::new("Stand von", "As of");

/// The button that opens the mail.
pub const READ_MAIL: Text = Text::new("Mail lesen", "Read mail");
/// The button that answers it.
pub const ANSWER: Text = Text::new("Antworten", "Reply");
/// The box of a line.
pub const TICK_OFF: Text = Text::new("Erledigt", "Done");
/// The word after ticking off.
pub const TICKED_OFF: Text = Text::new("Als erledigt abgehakt.", "Ticked off as done.");
/// Before the day until which something has to happen.
pub const UNTIL: Text = Text::new("Bis", "By");
/// Today, after "until".
pub const UNTIL_TODAY: Text = Text::new("heute", "today");
/// Tomorrow, after "until".
pub const UNTIL_TOMORROW: Text = Text::new("morgen", "tomorrow");
/// Shows the lines that do not fit.
pub const SHOW_ALL: Text = Text::new("Alle anzeigen", "Show all");
/// Folds them away again.
pub const SHOW_FEWER: Text = Text::new("Weniger anzeigen", "Show fewer");

/// Why a mail is important.
pub const WHY_STARRED: Text = Text::new("Von dir markiert", "Starred by you");
/// Why a mail is important.
pub const WHY_ALWAYS: Text = Text::new("Immer wichtig", "Always important");
/// Why a mail is important.
pub const WHY_REPLY: Text = Text::new("Antwort auf deine Mail", "A reply to your mail");
/// Before the name of the sender.
pub const WHY_KNOWN: Text = Text::new("Du schreibst mit", "You write with");
/// Why a mail is important.
pub const WHY_ONLY_ME: Text = Text::new("Nur an dich", "Only to you");
/// Before the day the mail names.
pub const WHY_DEADLINE: Text = Text::new("Frist am", "Due on");
/// Why a mail is important.
pub const WHY_QUESTION: Text = Text::new("Enthält eine Frage", "Asks you something");

/// Before the sender of a code to sign in.
pub const CODE_FROM: Text = Text::new("Anmeldecode von", "Sign-in code from");
/// The age of a code that just came.
pub const JUST_NOW: Text = Text::new("gerade eben", "just now");
/// The age of a code of one minute.
pub const ONE_MINUTE_AGO: Text = Text::new("vor 1 Minute", "1 minute ago");
/// Before the minutes of an older one.
pub const AGO_BEFORE: Text = Text::new("vor", "");
/// After them.
pub const MINUTES_AGO: Text = Text::new("Minuten", "minutes ago");
/// The button that copies a code.
pub const COPY_CODE: Text = Text::new("Kopieren", "Copy");

/// Heading of the other new mails.
pub const CAN_WAIT: Text = Text::new("Kann warten", "Can wait");
/// A kind of mail.
pub const KIND_COLLABORATION: Text = Text::new("Zusammenarbeit", "Shared work");
/// A kind of mail.
pub const KIND_PERSONAL: Text = Text::new("Persönlich", "Personal");
/// A kind of mail.
pub const KIND_ORDERS: Text = Text::new("Bestellungen", "Orders");
/// A kind of mail.
pub const KIND_NEWSLETTERS: Text = Text::new("Newsletter", "Newsletters");
/// A kind of mail.
pub const KIND_OTHER: Text = Text::new("Sonstiges", "Other");
