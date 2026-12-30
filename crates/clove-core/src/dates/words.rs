//! The names of months and days in both languages.

use jiff::civil::Weekday;

const MONTHS: [&[&str]; 12] = [
    &["januar", "jänner", "january", "jan"],
    &["februar", "february", "feb"],
    &["märz", "march", "mar", "mär"],
    &["april", "apr"],
    &["mai", "may"],
    &["juni", "june", "jun"],
    &["juli", "july", "jul"],
    &["august", "aug"],
    &["september", "sep", "sept"],
    &["oktober", "october", "okt", "oct"],
    &["november", "nov"],
    &["dezember", "december", "dez", "dec"],
];

/// The number of a month, `1` for January.
pub(crate) fn month(word: &str) -> Option<i8> {
    let word = word.trim_end_matches('.');
    let at = MONTHS.iter().position(|names| names.contains(&word))?;
    i8::try_from(at + 1).ok()
}

/// The number of a day in its month, as `12`, `12.` or `12th`.
pub(crate) fn ordinal(word: &str) -> Option<i8> {
    let endings = ["st", "nd", "rd", "th", "."];
    let mut endings = endings.iter();
    let number = endings
        .find_map(|end| word.strip_suffix(end))
        .unwrap_or(word);
    let digits = (1..=2).contains(&number.len()) && number.chars().all(|c| c.is_ascii_digit());
    let day = digits.then(|| number.parse::<i8>().ok()).flatten()?;
    (1..=31).contains(&day).then_some(day)
}

pub(crate) fn weekday(word: &str) -> Option<Weekday> {
    Some(match word {
        "montag" | "monday" => Weekday::Monday,
        "dienstag" | "tuesday" => Weekday::Tuesday,
        "mittwoch" | "wednesday" => Weekday::Wednesday,
        "donnerstag" | "thursday" => Weekday::Thursday,
        "freitag" | "friday" => Weekday::Friday,
        "samstag" | "sonnabend" | "saturday" => Weekday::Saturday,
        "sonntag" | "sunday" => Weekday::Sunday,
        _ => return None,
    })
}

/// How many days ahead a word such as "tomorrow" means.
pub(super) fn relative(word: &str) -> Option<i8> {
    match word {
        "heute" | "today" | "tonight" => Some(0),
        "morgen" | "tomorrow" => Some(1),
        "übermorgen" => Some(2),
        _ => None,
    }
}
