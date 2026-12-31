//! Putting a mail aside: until when, and under which heading it waits meanwhile.

use jiff::{
    ToSpan as _, ZonedDateTime,
    civil::{Date, Weekday},
};

/// The hour a mail comes back on a later day.
const MORNING: i8 = 8;
/// The hour it comes back on the same day.
const EVENING: i8 = 18;

/// The ready made times to choose from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    /// This evening.
    Tonight,
    /// The next morning.
    Tomorrow,
    /// The morning of the next Monday.
    NextWeek,
}

impl Choice {
    /// All of them, the nearest first.
    pub const ALL: [Self; 3] = [Self::Tonight, Self::Tomorrow, Self::NextWeek];

    /// When a mail put aside at `now` comes back, `None` once that time has passed.
    #[must_use]
    pub fn at(self, now: &ZonedDateTime) -> Option<ZonedDateTime> {
        let today = now.date();
        let (day, hour) = match self {
            Self::Tonight => (today, EVENING),
            Self::Tomorrow => (today.tomorrow().ok()?, MORNING),
            Self::NextWeek => (today.nth_weekday(1, Weekday::Monday).ok()?, MORNING),
        };
        later(day, hour, now)
    }
}

/// When a mail put aside until a chosen day comes back, `None` if that is not after `now`.
#[must_use]
pub fn on_day(day: Date, now: &ZonedDateTime) -> Option<ZonedDateTime> {
    later(day, MORNING, now)
}

fn later(day: Date, hour: i8, now: &ZonedDateTime) -> Option<ZonedDateTime> {
    let time = day
        .at(hour, 0, 0, 0)
        .to_zoned_datetime(now.time_zone().clone())
        .ok()?;
    (time > *now).then_some(time)
}

/// The headings of the mails that wait, the nearest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    /// They come back today.
    Today,
    /// Tomorrow.
    Tomorrow,
    /// Later in this week, which ends on Sunday.
    ThisWeek,
    /// In the week after.
    NextWeek,
    /// Any time after that.
    Later,
}

/// Under which heading a mail stands that comes back on `day`.
#[must_use]
pub fn group(day: Date, today: Date) -> Group {
    let days = (day - today).get_days();
    let to_sunday = i32::from(6 - today.weekday().to_monday_zero_offset());
    match days {
        ..=0 => Group::Today,
        1 => Group::Tomorrow,
        _ if days <= to_sunday => Group::ThisWeek,
        _ if days <= to_sunday + 7 => Group::NextWeek,
        _ => Group::Later,
    }
}

/// The days a month view shows: whole weeks from Monday that hold the month of `day`.
#[must_use]
pub fn month_days(day: Date) -> Vec<Date> {
    let first = day.first_of_month();
    let back = i64::from(first.weekday().to_monday_zero_offset());
    let start = first.checked_sub(back.days()).unwrap_or(first);
    let shown = back + i64::from(first.days_in_month());
    let weeks = (shown + 6) / 7;
    start
        .series(1.day())
        .take(usize::try_from(weeks * 7).unwrap_or_default())
        .collect()
}

#[cfg(test)]
mod tests {
    use jiff::{civil::date, tz::TimeZone};

    use super::*;

    fn at(day: Date, hour: i8) -> ZonedDateTime {
        day.at(hour, 0, 0, 0)
            .to_zoned_datetime(TimeZone::UTC)
            .unwrap()
    }

    #[test]
    fn each_choice_names_a_time_after_now() {
        // A Wednesday.
        let now = at(date(2026, 12, 30), 9);
        let back = Choice::ALL.map(|choice| choice.at(&now));

        assert_eq!(back[0], Some(at(date(2026, 12, 30), 18)));
        assert_eq!(back[1], Some(at(date(2026, 12, 31), 8)));
        assert_eq!(back[2], Some(at(date(2027, 1, 4), 8)));
    }

    #[test]
    fn the_evening_is_gone_once_it_is_there_and_a_monday_means_the_next_one() {
        let now = at(date(2027, 1, 4), 18);

        assert_eq!(Choice::Tonight.at(&now), None);
        assert_eq!(Choice::NextWeek.at(&now), Some(at(date(2027, 1, 11), 8)));
    }

    #[test]
    fn a_chosen_day_counts_from_its_morning() {
        let now = at(date(2026, 12, 30), 9);

        assert_eq!(on_day(date(2026, 12, 30), &now), None);
        assert_eq!(
            on_day(date(2027, 2, 1), &now),
            Some(at(date(2027, 2, 1), 8))
        );
    }

    #[test]
    fn a_waiting_mail_stands_under_its_day_or_week() {
        // A Wednesday.
        let today = date(2026, 12, 30);
        let under = |day| group(day, today);

        assert_eq!(under(today), Group::Today);
        assert_eq!(under(date(2026, 12, 31)), Group::Tomorrow);
        assert_eq!(under(date(2027, 1, 3)), Group::ThisWeek);
        assert_eq!(under(date(2027, 1, 4)), Group::NextWeek);
        assert_eq!(under(date(2027, 1, 10)), Group::NextWeek);
        assert_eq!(under(date(2027, 1, 11)), Group::Later);
    }

    #[test]
    fn a_month_is_shown_in_whole_weeks() {
        let days = month_days(date(2027, 1, 15));

        assert_eq!(days.first(), Some(&date(2026, 12, 28)));
        assert_eq!(days.last(), Some(&date(2027, 1, 31)));
        assert_eq!(days.len(), 35);
    }
}
