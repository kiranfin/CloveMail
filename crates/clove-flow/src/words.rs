//! The greeting and the day in words.

use clove_ui::strings;
use jiff::{ZonedDateTime, civil::Date};

/// The greeting for the time of day.
#[must_use]
pub fn greeting(now: &ZonedDateTime) -> strings::Text {
    match now.hour() {
        5..=10 => strings::GOOD_MORNING,
        11..=17 => strings::GOOD_DAY,
        _ => strings::GOOD_EVENING,
    }
}

/// The name of the month of `date`.
#[must_use]
pub fn long_month(date: Date) -> &'static str {
    let index = usize::from(date.month().unsigned_abs()).saturating_sub(1);
    strings::LONG_MONTHS
        .get(index)
        .map_or("", |month| month.get())
}

/// A day with its month written out, in the order of the language.
#[must_use]
pub fn day_and_month(date: Date) -> String {
    let (day, month) = (date.day(), long_month(date));
    if strings::AFTER_DAY.get().is_empty() {
        format!("{month} {day}")
    } else {
        format!("{day}. {month}")
    }
}

/// "Wednesday, 30 December".
#[must_use]
pub fn today_in_words(now: &ZonedDateTime) -> String {
    let index = usize::from(now.weekday().to_monday_zero_offset().unsigned_abs());
    let weekday = strings::WEEKDAYS.get(index).map_or("", |day| day.get());
    format!("{weekday}, {}", day_and_month(now.date()))
}
