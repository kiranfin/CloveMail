//! The headings the mails are grouped under.

use clove_core::UiLanguage;
use clove_ui::strings;
use jiff::{Timestamp, ToSpan as _, ZonedDateTime};

/// When a mail came, as the list groups it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Day {
    Today,
    Yesterday,
    /// The five days before yesterday.
    LastWeek,
    /// Older, by month and year, and whether that year is the running one.
    Month {
        month: i8,
        year: i16,
        this_year: bool,
    },
}

impl Day {
    /// The group of a mail received at `received`, seen from `now`.
    pub(crate) fn of(received: i64, now: &ZonedDateTime) -> Self {
        let at = Timestamp::from_second(received).unwrap_or_default();
        let date = at.to_zoned_datetime(now.time_zone().clone()).date();
        let today = now.date();
        if date >= today {
            return Self::Today;
        }
        if today.yesterday().is_ok_and(|yesterday| date == yesterday) {
            return Self::Yesterday;
        }
        if today.checked_sub(7.days()).is_ok_and(|week| date > week) {
            return Self::LastWeek;
        }
        Self::Month {
            month: date.month(),
            year: date.year(),
            this_year: date.year() == today.year(),
        }
    }

    /// The heading, in the language of the phone.
    pub(crate) fn heading(self, language: UiLanguage) -> String {
        let named = |text: strings::Text| text.in_language(language).to_owned();
        match self {
            Self::Today => named(strings::TODAY),
            Self::Yesterday => named(strings::YESTERDAY),
            Self::LastWeek => named(strings::PHONE_LAST_WEEK),
            Self::Month {
                month,
                year,
                this_year,
            } => {
                let index = usize::from(month.unsigned_abs()).saturating_sub(1);
                let name = strings::LONG_MONTHS
                    .get(index)
                    .map_or_else(String::new, |&month| named(month));
                if this_year {
                    name
                } else {
                    format!("{name} {year}")
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use jiff::{civil, tz::TimeZone};

    use super::*;

    fn at(year: i16, month: i8, day: i8) -> ZonedDateTime {
        let time = civil::date(year, month, day).at(12, 0, 0, 0);
        time.to_zoned_datetime(TimeZone::UTC).expect("a real day")
    }

    fn heading(year: i16, month: i8, day: i8) -> String {
        let received = at(year, month, day).timestamp().as_second();
        Day::of(received, &at(2027, 1, 8)).heading(UiLanguage::German)
    }

    #[test]
    fn a_mail_is_grouped_by_its_age() {
        assert_eq!(heading(2027, 1, 8), "Heute");
        assert_eq!(heading(2027, 1, 7), "Gestern");
        assert_eq!(heading(2027, 1, 2), "Letzte Woche");
        assert_eq!(heading(2027, 1, 1), "Januar");
        assert_eq!(heading(2026, 12, 24), "Dezember 2026");
    }

    #[test]
    fn the_headings_follow_the_language() {
        let received = at(2027, 1, 7).timestamp().as_second();

        let day = Day::of(received, &at(2027, 1, 8));

        assert_eq!(day.heading(UiLanguage::English), "Yesterday");
    }
}
