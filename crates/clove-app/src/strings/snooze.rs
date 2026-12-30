//! Texts of putting a mail aside.

use super::Text;

/// The button that brings a mail back the next morning.
pub const REMIND_TOMORROW: Text = Text::new("Morgen erinnern", "Remind me tomorrow");
/// The button beside it, with the other times.
pub const OTHER_TIME: Text = Text::new("Anderer Zeitpunkt", "Another time");
/// A time to choose.
pub const TONIGHT: Text = Text::new("Heute Abend", "This evening");
/// A time to choose, and a heading.
pub const TOMORROW: Text = Text::new("Morgen", "Tomorrow");
/// A time to choose, and a heading.
pub const NEXT_WEEK: Text = Text::new("Nächste Woche", "Next week");
/// Opens the calendar.
pub const PICK_DATE: Text = Text::new("Datum wählen …", "Pick a date …");
/// Heading of the calendar.
pub const PICK_DATE_TITLE: Text = Text::new("Wann erinnern?", "Remind me when?");
/// Below the calendar.
pub const PICK_DATE_NOTE: Text = Text::new(
    "Die Mail kommt an diesem Tag um 8 Uhr zurück.",
    "The mail comes back on that day at 8:00.",
);
/// The button of the calendar.
pub const REMIND: Text = Text::new("Erinnern", "Remind me");
/// The arrow of the calendar.
pub const MONTH_BEFORE: Text = Text::new("Monat davor", "Previous month");
/// The arrow of the calendar.
pub const MONTH_AFTER: Text = Text::new("Monat danach", "Next month");
/// The days of the week in short, from Monday.
pub const SHORT_WEEKDAYS: [Text; 7] = [
    Text::new("Mo", "Mon"),
    Text::new("Di", "Tue"),
    Text::new("Mi", "Wed"),
    Text::new("Do", "Thu"),
    Text::new("Fr", "Fri"),
    Text::new("Sa", "Sat"),
    Text::new("So", "Sun"),
];
/// Before the time in the word after putting a mail aside.
pub const SNOOZED_UNTIL: Text = Text::new("Zurückgelegt bis", "Put aside until");
/// Why a mail that came back is on the start page.
pub const WHY_RETURNED: Text = Text::new("Zurückgelegt", "Put aside earlier");

/// The page of the mails that wait, and its entry in the side panel.
pub const LATER: Text = Text::new("Morgen und später", "Tomorrow and later");
/// Below its heading.
pub const LATER_NOTE: Text = Text::new(
    "Diese Mails kommen von selbst zurück, oder sofort, wenn jemand darauf antwortet.",
    "These mails come back by themselves, or at once when somebody answers them.",
);
/// A heading of that page.
pub const LATER_TODAY: Text = Text::new("Heute", "Today");
/// A heading of that page.
pub const LATER_THIS_WEEK: Text = Text::new("Diese Woche", "This week");
/// A heading of that page.
pub const LATER_AFTER: Text = Text::new("Später", "Later");
/// The button of a row.
pub const BRING_BACK: Text = Text::new("Zurückholen", "Bring back");
/// The page while nothing waits.
pub const NOTHING_LATER: Text = Text::new(
    "Gerade liegt nichts für später bereit.",
    "Nothing is put aside right now.",
);
/// The database could not be read for the page.
pub const LATER_FAILED: Text = Text::new(
    "Die zurückgelegten Mails konnten nicht gelesen werden.",
    "The mails put aside could not be read.",
);
/// The page before it was read.
pub const LATER_LOADING: Text = Text::new("Liest die Mails", "Reading the mails");
