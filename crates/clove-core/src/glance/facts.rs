//! The days, amounts and times of day that a sentence names.

use super::words::{Word, has};
use crate::dates::{month, ordinal, weekday};

/// Words and signs of money.
const CURRENCIES: &str = "eur|euro|euros|cent|usd|gbp|chf|franken|dollar|dollars|pounds|€|$|£";
/// Words after which a day is one to keep.
const UNTIL: &str = "bis|by|until|before|spätestens|closes|due|frist|deadline";
/// Words after which a length of time is one.
const WITHIN: &str = "innerhalb|within|binnen";

/// What a sentence names, written so that two ways of naming the same compare as equal.
#[derive(Default)]
pub(super) struct Facts {
    pub days: Vec<String>,
    pub amounts: Vec<String>,
    pub time: bool,
}

impl Facts {
    /// Whether it names anything that can be a new value.
    pub(super) fn any(&self) -> bool {
        self.time || !self.days.is_empty() || !self.amounts.is_empty()
    }

    /// Whether it names something, and nothing that `other` does not name too.
    pub(super) fn within(&self, other: &Self) -> bool {
        let among = |own: &[String], theirs: &[String]| own.iter().all(|one| theirs.contains(one));
        (!self.days.is_empty() || !self.amounts.is_empty())
            && among(&self.days, &other.days)
            && among(&self.amounts, &other.amounts)
    }
}

/// `31.01.` or `31.01.2027`, as day and month.
fn numeric_day(word: &Word) -> Option<String> {
    let parts: Vec<Option<u16>> = word
        .plain
        .split('.')
        .map(|part| part.parse().ok())
        .collect();
    match parts.as_slice() {
        [Some(day @ 1..=31), Some(month @ 1..=12)] if word.dotted => Some(format!("{day}.{month}")),
        [Some(day @ 1..=31), Some(month @ 1..=12), Some(_)] => Some(format!("{day}.{month}")),
        _ => None,
    }
}

/// `12. Januar`, `12 January` or `January 12th`.
fn named_day(first: &str, second: &str) -> Option<String> {
    let (day, month) = match (ordinal(first), month(second)) {
        (Some(day), Some(month)) => (day, month),
        _ => (ordinal(second)?, month(first)?),
    };
    Some(format!("{day}.{month}"))
}

/// A day of the week, also in words such as `Montagabend`.
fn week_day(word: &str) -> Option<String> {
    let ends = ["abend", "morgen", "früh", "nachmittag"];
    let day = ends.iter().find_map(|end| word.strip_suffix(end));
    weekday(day.unwrap_or(word)).map(|day| format!("{day:?}"))
}

fn days(words: &[Word]) -> Vec<String> {
    let numeric = words.iter().filter_map(numeric_day);
    let weekly = words.iter().filter_map(|word| week_day(&word.plain));
    let named = words
        .windows(2)
        .filter_map(|two| named_day(&two[0].plain, &two[1].plain));
    numeric.chain(named).chain(weekly).collect()
}

fn is_number(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_digit())
        && word.chars().all(|c| c.is_ascii_digit() || ".,".contains(c))
}

fn amounts(words: &[Word]) -> Vec<String> {
    let currency = |word: &str| CURRENCIES.split('|').any(|one| one == word);
    let attached = words.iter().filter_map(|word| {
        let number = word.plain.trim_matches(['$', '€', '£']);
        (number != word.plain && is_number(number)).then(|| number.to_owned())
    });
    let apart = words.windows(2).filter_map(|two| {
        let (first, second) = (&two[0].plain, &two[1].plain);
        let after = is_number(first) && currency(second);
        let before = currency(first) && is_number(second);
        let number = if after { first } else { second };
        (after || before).then(|| number.clone())
    });
    attached.chain(apart).collect()
}

/// `14:30`, `10 Uhr` or `7 pm`.
fn is_time(words: &[Word]) -> bool {
    let clock = |word: &str| {
        let parts = word.split_once(':');
        parts.is_some_and(|(hours, minutes)| is_number(hours) && is_number(minutes))
    };
    words.iter().any(|word| clock(&word.plain)) || has(words, &["# uhr|am|pm|a.m|p.m"])
}

pub(super) fn facts(words: &[Word]) -> Facts {
    Facts {
        days: days(words),
        amounts: amounts(words),
        time: is_time(words),
    }
}

/// Whether the word at `at` begins something that says when.
fn is_when(words: &[Word], at: usize) -> bool {
    let word = &words[at];
    let next = words.get(at + 1).map_or("", |next| next.plain.as_str());
    let spoken = [
        "morgen",
        "heute",
        "tomorrow",
        "today",
        "ende",
        "end",
        "monatsende",
    ];
    numeric_day(word).is_some()
        || week_day(&word.plain).is_some()
        || month(&word.plain).is_some()
        || (ordinal(&word.plain).is_some() && month(next).is_some())
        || spoken.contains(&word.plain.as_str())
}

/// Whether the sentence says until when something has to happen.
pub(super) fn names_a_deadline(words: &[Word]) -> bool {
    let until = |at: &usize| UNTIL.split('|').any(|one| one == words[*at].plain);
    let mut after = (0..words.len()).filter(until);
    let when = after.any(|at| (at + 1..words.len().min(at + 4)).any(|next| is_when(words, next)));
    let span = format!("{WITHIN} .. tag*|woche*|monat*|day*|week*|month*");
    when || has(words, &[&span])
}
