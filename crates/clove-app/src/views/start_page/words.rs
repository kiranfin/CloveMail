//! The sentences of the start page: greeting, count, days and reasons.

use clove_core::importance::Reason;
use jiff::{ToSpan as _, ZonedDateTime, civil::Date};

use crate::{strings, views::inbox::date_label};

/// The greeting for the time of day.
pub(super) fn greeting(now: &ZonedDateTime) -> strings::Text {
    match now.hour() {
        5..=10 => strings::GOOD_MORNING,
        11..=17 => strings::GOOD_DAY,
        _ => strings::GOOD_EVENING,
    }
}

fn long_month(date: Date) -> &'static str {
    let index = usize::from(date.month().unsigned_abs()).saturating_sub(1);
    strings::LONG_MONTHS
        .get(index)
        .map_or("", |month| month.get())
}

/// A day with its month written out, in the order of the language.
fn day_and_month(date: Date) -> String {
    let (day, month) = (date.day(), long_month(date));
    if strings::AFTER_DAY.get().is_empty() {
        format!("{month} {day}")
    } else {
        format!("{day}. {month}")
    }
}

/// "Wednesday, 30 December".
pub(super) fn today_in_words(now: &ZonedDateTime) -> String {
    let index = usize::from(now.weekday().to_monday_zero_offset().unsigned_abs());
    let weekday = strings::WEEKDAYS.get(index).map_or("", |day| day.get());
    format!("{weekday}, {}", day_and_month(now.date()))
}

/// How many mails matter, `None` for none.
pub(super) fn how_many(tasks: usize, others: bool) -> Option<String> {
    let index = tasks.checked_sub(1)?;
    let count = strings::COUNTS
        .get(index)
        .map_or_else(|| tasks.to_string(), |word| word.get().to_owned());
    let matter = if tasks == 1 {
        strings::ONE_MATTERS
    } else {
        strings::MANY_MATTER
    };
    let mut sentence = format!("{count} {matter}");
    if others {
        sentence = format!("{sentence} {}", strings::REST_CAN_WAIT);
    }
    Some(sentence)
}

/// When a mail comes back: the hour today, the weekday within the next days, else the date.
pub(in crate::views) fn until_words(until: &ZonedDateTime, now: &ZonedDateTime) -> String {
    let time = format!("{:02}:{:02}", until.hour(), until.minute());
    let day = until.date();
    let days = (day - now.date()).get_days();
    if days <= 0 {
        return time;
    }
    if days < 7 {
        let index = usize::from(day.weekday().to_monday_zero_offset().unsigned_abs());
        let weekday = strings::SHORT_WEEKDAYS
            .get(index)
            .map_or("", |day| day.get());
        return format!("{weekday} {time}");
    }
    format!("{} {time}", day_and_month(day))
}

/// A month with its year, above its days.
pub(in crate::views) fn month_title(day: Date) -> String {
    format!("{} {}", long_month(day), day.year())
}

/// A whole date, as it is said for a day of the calendar.
pub(in crate::views) fn whole_date(day: Date) -> String {
    format!("{} {}", day_and_month(day), day.year())
}

/// What stands at the right of a line: until when, or else when it came.
pub(super) fn line_date(deadline: Option<Date>, received: i64, now: &ZonedDateTime) -> String {
    let Some(day) = deadline else {
        return date_label(received, now);
    };
    let today = now.date();
    if day == today {
        format!("{} {}", strings::UNTIL, strings::UNTIL_TODAY)
    } else if today.checked_add(1.day()).is_ok_and(|next| day == next) {
        format!("{} {}", strings::UNTIL, strings::UNTIL_TOMORROW)
    } else {
        day_and_month(day)
    }
}

/// Why a mail is there, in words. `None` for signs that are never named.
pub(super) fn reason_text(reason: Reason, sender: &str) -> Option<String> {
    let text = match reason {
        Reason::Starred => strings::WHY_STARRED,
        Reason::AlwaysImportant => strings::WHY_ALWAYS,
        Reason::ReplyToMine => strings::WHY_REPLY,
        Reason::OnlyMe => strings::WHY_ONLY_ME,
        Reason::Question => strings::WHY_QUESTION,
        Reason::KnownSender => return Some(format!("{} {sender}", strings::WHY_KNOWN)),
        Reason::Deadline(day) => {
            return Some(format!("{} {}", strings::WHY_DEADLINE, day_and_month(day)));
        }
        Reason::NeverImportant
        | Reason::Spam
        | Reason::Urgent
        | Reason::CopyOnly
        | Reason::List
        | Reason::NoReply => return None,
    };
    Some(text.get().to_owned())
}

/// A sign as the card names it, with every one of them.
pub(super) fn sign_text(reason: Reason, sender: &str) -> String {
    let text = match reason {
        Reason::Urgent => strings::WHY_URGENT,
        Reason::CopyOnly => strings::WHY_COPY,
        Reason::List => strings::WHY_LIST,
        Reason::NoReply => strings::WHY_NO_REPLY,
        Reason::NeverImportant => strings::NEVER_IMPORTANT,
        Reason::Spam => strings::FOLDER_SPAM,
        named => return reason_text(named, sender).unwrap_or_default(),
    };
    text.get().to_owned()
}

/// How long an answer is waited for, from the day the mail was sent.
pub(super) fn waiting_since(sent: Date, today: Date) -> String {
    let days = (today - sent).get_days();
    match days {
        ..=0 => strings::SINCE_TODAY.get().to_owned(),
        1 => strings::SINCE_YESTERDAY.get().to_owned(),
        _ => {
            let index = usize::try_from(days - 1).unwrap_or_default();
            let count = strings::COUNTS
                .get(index)
                .map_or_else(|| days.to_string(), |word| word.get().to_lowercase());
            format!("{} {count} {}", strings::SINCE, strings::DAYS)
        }
    }
}

/// How old a code is.
pub(super) fn age(seconds: i64) -> String {
    match seconds / 60 {
        ..=0 => strings::JUST_NOW.get().to_owned(),
        1 => strings::ONE_MINUTE_AGO.get().to_owned(),
        minutes => {
            let before = strings::AGO_BEFORE.get();
            let said = format!("{before} {minutes} {}", strings::MINUTES_AGO);
            said.trim_start().to_owned()
        }
    }
}

/// A code as it is read: six digits in two halves.
pub(super) fn grouped(code: &str) -> String {
    if code.len() == 6 && code.bytes().all(|b| b.is_ascii_digit()) {
        format!("{} {}", &code[..3], &code[3..])
    } else {
        code.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use jiff::{civil, tz::TimeZone};

    use super::*;

    fn now() -> ZonedDateTime {
        let time = civil::date(2026, 12, 30).at(8, 0, 0, 0);
        time.to_zoned_datetime(TimeZone::UTC).unwrap()
    }

    #[test]
    fn the_page_greets_and_says_the_day() {
        assert_eq!(greeting(&now()).get(), "Guten Morgen");
        assert_eq!(today_in_words(&now()), "Mittwoch, 30. Dezember");
    }

    #[test]
    fn the_count_is_said_in_words() {
        assert_eq!(how_many(0, true), None);
        let one = how_many(1, false).unwrap();
        assert_eq!(one, "Eine Sache ist heute wichtig.");
        let four = how_many(4, true).unwrap();
        assert_eq!(
            four,
            "Vier Sachen sind heute wichtig. Der Rest kann warten."
        );
        assert!(how_many(13, false).unwrap().starts_with("13 Sachen"));
    }

    #[test]
    fn a_near_deadline_is_said_as_a_word() {
        let on = |day| line_date(Some(day), 0, &now());

        assert_eq!(on(civil::date(2026, 12, 30)), "Bis heute");
        assert_eq!(on(civil::date(2026, 12, 31)), "Bis morgen");
        assert_eq!(on(civil::date(2027, 1, 4)), "4. Januar");
    }

    #[test]
    fn a_return_is_said_by_hour_weekday_or_date() {
        let on = |day: Date, hour| {
            let until = day
                .at(hour, 0, 0, 0)
                .to_zoned_datetime(TimeZone::UTC)
                .unwrap();
            until_words(&until, &now())
        };

        assert_eq!(on(civil::date(2026, 12, 30), 18), "18:00");
        assert_eq!(on(civil::date(2026, 12, 31), 8), "Do 08:00");
        assert_eq!(on(civil::date(2027, 1, 6), 8), "6. Januar 08:00");
    }

    #[test]
    fn waiting_is_counted_in_days_and_small_ones_in_words() {
        let since = |day| waiting_since(day, now().date());

        assert_eq!(since(civil::date(2026, 12, 30)), "seit heute");
        assert_eq!(since(civil::date(2026, 12, 29)), "seit gestern");
        assert_eq!(since(civil::date(2026, 12, 27)), "seit drei Tagen");
        assert_eq!(since(civil::date(2026, 12, 10)), "seit 20 Tagen");
    }

    #[test]
    fn a_code_is_read_in_halves_and_ages_in_minutes() {
        assert_eq!(grouped("482913"), "482 913");
        assert_eq!(grouped("A1B2"), "A1B2");
        assert_eq!(age(30), "gerade eben");
        assert_eq!(age(250), "vor 4 Minuten");
    }
}
