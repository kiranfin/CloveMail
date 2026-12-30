//! Dates and deadlines that a mail names, in German and English. They are read from the day
//! the mail was sent, so that "by Friday" keeps its meaning. When in doubt there is no date.

mod words;

use jiff::{ToSpan as _, civil::Date};

use words::relative;
pub(crate) use words::{month, ordinal, weekday};

/// Words after which a day is meant as one to keep.
const PREPOSITIONS: [&str; 12] = [
    "bis", "am", "zum", "ab", "by", "until", "before", "on", "due", "frist", "deadline", "abgabe",
];
/// Words that may stand between such a word and the day.
const FILLERS: [&str; 5] = ["spätestens", "einschließlich", "den", "dem", "the"];
/// A day without a year is only believed if it lies this close ahead.
const YEARLESS_DAYS: i32 = 180;
/// A day with its year may lie this far ahead.
const DATED_DAYS: i32 = 366;

/// The words of a text as they are compared.
fn tokens(text: &str) -> Vec<String> {
    let edge = |c: char| ",;:!?()[]\"'„“”".contains(c);
    text.split_whitespace()
        .map(|word| word.trim_matches(edge).to_lowercase())
        .filter(|word| !word.is_empty())
        .collect()
}

/// Whether the word before `at` says that a day follows.
fn announced(words: &[String], at: usize) -> bool {
    let mut before = words[..at].iter().rev();
    let found = before.find(|word| !FILLERS.contains(&word.as_str()));
    found.is_some_and(|word| PREPOSITIONS.contains(&word.trim_end_matches(':')))
}

/// The day with this month and number that comes next, if the mail can mean it.
fn resolve(year: Option<i16>, month: i8, day: i8, sent: Date) -> Option<Date> {
    let ahead = |date: Date| date.since(sent).ok().map(|span| span.get_days());
    let fits = |date: &Date, most| ahead(*date).is_some_and(|days| (0..=most).contains(&days));
    if let Some(year) = year {
        let date = Date::new(year, month, day).ok()?;
        return Some(date).filter(|date| fits(date, DATED_DAYS));
    }
    let years = [sent.year(), sent.year().saturating_add(1)];
    let mut dates = years
        .into_iter()
        .filter_map(|year| Date::new(year, month, day).ok());
    dates.find(|date| fits(date, YEARLESS_DAYS))
}

fn year(word: &str) -> Option<i16> {
    let word = word.trim_end_matches('.');
    let digits = word.chars().all(|c| c.is_ascii_digit());
    match word.len() {
        4 if digits => word.parse().ok().filter(|year| (2000..2100).contains(year)),
        2 if digits => word.parse::<i16>().ok().map(|year| 2000 + year),
        _ => None,
    }
}

/// `12.01.`, `12.01.2027`, or after a preposition also `1.3.`.
fn numeric(words: &[String], at: usize, sent: Date) -> Option<Date> {
    let mut parts = words[at].split('.');
    let (day, month) = (parts.next()?, parts.next()?);
    let rest: Vec<&str> = parts.collect();
    let written = rest.first().copied().filter(|part| !part.is_empty());
    let year = match written {
        Some(part) => Some(year(part)?),
        None => None,
    };
    // Without a year it could be a chapter or a version number, unless it looks like a date.
    let padded = day.len() == 2 && month.len() == 2 && !rest.is_empty();
    if year.is_none() && !padded && !announced(words, at) {
        return None;
    }
    if day.len() > 2 || month.len() > 2 || rest.iter().skip(1).any(|part| !part.is_empty()) {
        return None;
    }
    resolve(year, month.parse().ok()?, day.parse().ok()?, sent)
}

/// `12. Januar`, `12 January` or `January 12th`, each with or without a year.
fn named(words: &[String], at: usize, sent: Date) -> Option<Date> {
    let next = words.get(at + 1)?;
    let (month, day) = match (ordinal(&words[at]), month(next)) {
        (Some(day), Some(month)) => (month, day),
        _ => (month(&words[at])?, ordinal(next)?),
    };
    let written = words.get(at + 2).filter(|word| word.len() >= 4);
    resolve(written.and_then(|word| year(word)), month, day, sent)
}

/// `bis Freitag` or `by tomorrow`. Such words alone are too often no deadline.
fn spoken(words: &[String], at: usize, sent: Date) -> Option<Date> {
    if !announced(words, at) {
        return None;
    }
    let word = words[at].trim_end_matches('.');
    if let Some(days) = relative(word) {
        return sent.checked_add(i64::from(days).days()).ok();
    }
    let wanted = weekday(word)?;
    // On the same weekday it could be today or in a week.
    if wanted == sent.weekday() {
        return None;
    }
    sent.nth_weekday(1, wanted).ok()
}

/// The deadline `text` names, seen from the day the mail was sent: the first day behind a
/// word such as "bis" or "by", or else the first day at all.
#[must_use]
pub fn deadline(text: &str, sent: Date) -> Option<Date> {
    let words = tokens(text);
    let mut first = None;
    for at in 0..words.len() {
        let found = numeric(&words, at, sent)
            .or_else(|| named(&words, at, sent))
            .or_else(|| spoken(&words, at, sent));
        let Some(date) = found else { continue };
        if announced(&words, at) {
            return Some(date);
        }
        first.get_or_insert(date);
    }
    first
}

#[cfg(test)]
mod tests;
