//! What the start page shows of the mails: how far back it looks and in which order the
//! important ones stand.

use std::cmp::Reverse;

use jiff::civil::Date;

/// How long an important mail stays while nothing is done with it, in seconds. A mail from
/// Friday must not be gone on Monday.
pub const OPEN_FOR: i64 = 14 * 24 * 60 * 60;
/// How long a code to sign in gets its own line, in seconds.
pub const CODE_FOR: i64 = 30 * 60;
/// How many important mails are listed before the rest has to be asked for.
pub const LISTED: usize = 7;

/// Sorts important mails: those with a day first, the nearest day before the others, then
/// the newest. `of` says the day and the time of arrival of one.
pub fn order<T>(mails: &mut [T], of: impl Fn(&T) -> (Option<Date>, i64)) {
    mails.sort_by_key(|mail| {
        let (day, received) = of(mail);
        (day.is_none(), day, Reverse(received))
    });
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    #[test]
    fn a_nearer_day_comes_first_and_mails_without_one_by_age() {
        let mut mails = [
            (None, 1),
            (Some(date(2027, 1, 15)), 2),
            (None, 3),
            (Some(date(2026, 12, 31)), 0),
        ];

        order(&mut mails, |&(day, received)| (day, received));

        assert_eq!(mails.map(|(_, received)| received), [0, 2, 3, 1]);
    }
}
