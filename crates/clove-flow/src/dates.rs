//! When a mail came, as short as the list needs it.

use jiff::{Timestamp, ZonedDateTime, tz::TimeZone};

use clove_ui::strings;

/// The time for today, "yesterday", day and month within the year of `now`, and the whole
/// date before that. Days are those of the time zone of `now`.
#[must_use]
pub fn date_label(received: i64, now: &ZonedDateTime) -> String {
    let Ok(at) = Timestamp::from_second(received) else {
        return String::new();
    };
    let at = at.to_zoned_datetime(now.time_zone().clone());
    let (date, today) = (at.date(), now.date());
    if date == today {
        return format!("{:02}:{:02}", at.hour(), at.minute());
    }
    if today.yesterday().is_ok_and(|yesterday| date == yesterday) {
        return strings::YESTERDAY.get().to_owned();
    }
    let (day, month) = (date.day(), date.month());
    if date.year() == today.year() {
        let index = usize::from(month.unsigned_abs()).saturating_sub(1);
        let name = strings::MONTHS.get(index).map_or("", |month| month.get());
        return format!("{day}{} {name}", strings::AFTER_DAY.get());
    }
    let sign = strings::DATE_SIGN.get();
    format!("{day:02}{sign}{month:02}{sign}{}", date.year())
}

/// Day and time as the reader shows them: "today" or the date, and the time of day.
#[must_use]
pub fn long_date(received: i64, now: &ZonedDateTime) -> String {
    let Ok(at) = Timestamp::from_second(received) else {
        return String::new();
    };
    let at = at.to_zoned_datetime(now.time_zone().clone());
    let time = format!("{:02}:{:02}", at.hour(), at.minute());
    let day = if at.date() == now.date() {
        strings::TODAY.get().to_owned()
    } else {
        date_label(received, now)
    };
    format!("{day}, {time}")
}

/// The whole date and time, for words that are read later than today.
#[must_use]
pub fn full_date(received: i64, zone: &TimeZone) -> String {
    let Ok(at) = Timestamp::from_second(received) else {
        return String::new();
    };
    let at = at.to_zoned_datetime(zone.clone());
    let sign = strings::DATE_SIGN.get();
    let (day, month, year) = (at.day(), at.month(), at.year());
    let (hour, minute) = (at.hour(), at.minute());
    format!("{day:02}{sign}{month:02}{sign}{year}, {hour:02}:{minute:02}")
}

#[cfg(test)]
mod tests {
    use jiff::civil;

    use super::*;

    fn at(year: i16, month: i8, day: i8, hour: i8) -> ZonedDateTime {
        let time = civil::date(year, month, day).at(hour, 4, 0, 0);
        time.to_zoned_datetime(TimeZone::UTC).unwrap()
    }

    fn label(received: &ZonedDateTime) -> String {
        date_label(received.timestamp().as_second(), &at(2026, 12, 30, 12))
    }

    #[test]
    fn a_date_is_as_short_as_its_age_allows() {
        assert_eq!(label(&at(2026, 12, 30, 8)), "08:04");
        assert_eq!(label(&at(2026, 12, 29, 23)), "Gestern");
        assert_eq!(label(&at(2026, 12, 23, 8)), "23. Dez.");
        assert_eq!(label(&at(2025, 1, 5, 8)), "05.01.2025");
    }

    #[test]
    fn the_reader_adds_the_time_of_day() {
        let long = |received: &ZonedDateTime| {
            long_date(received.timestamp().as_second(), &at(2026, 12, 30, 12))
        };

        assert_eq!(long(&at(2026, 12, 30, 8)), "Heute, 08:04");
        assert_eq!(long(&at(2026, 12, 29, 23)), "Gestern, 23:04");
        assert_eq!(long(&at(2025, 1, 5, 8)), "05.01.2025, 08:04");
    }

    #[test]
    fn a_time_nobody_can_have_says_nothing() {
        assert_eq!(date_label(i64::MAX, &at(2026, 12, 30, 12)), "");
    }
}
