use jiff::civil::{Date, date};

use super::deadline;

/// A Monday.
const SENT: Date = date(2026, 12, 28);

fn check(cases: &[(&str, Option<Date>)]) {
    for &(text, expected) in cases {
        assert_eq!(deadline(text, SENT), expected, "{text}");
    }
}

#[test]
fn a_day_without_a_year_lies_ahead_across_the_turn_of_the_year() {
    check(&[
        ("Frist am 12. Januar", Some(date(2027, 1, 12))),
        ("bitte bis zum 12.01.", Some(date(2027, 1, 12))),
        ("by Jan 12", Some(date(2027, 1, 12))),
        ("due 3rd February", Some(date(2027, 2, 3))),
        ("Treffen am 31.12.", Some(date(2026, 12, 31))),
        ("Heute, 28.12.", Some(SENT)),
        ("bis 1.3.", Some(date(2027, 3, 1))),
    ]);
}

#[test]
fn weekdays_and_words_count_from_the_day_of_the_mail() {
    check(&[
        ("Antwort bis Freitag", Some(date(2027, 1, 1))),
        ("reply by Thursday, please", Some(date(2026, 12, 31))),
        ("bis morgen Abend", Some(date(2026, 12, 29))),
        ("by tomorrow", Some(date(2026, 12, 29))),
        ("bis spätestens übermorgen", Some(date(2026, 12, 30))),
    ]);
}

#[test]
fn a_written_year_is_taken_as_it_is() {
    check(&[
        ("bis 15.02.2027", Some(date(2027, 2, 15))),
        ("until March 1 2027", Some(date(2027, 3, 1))),
        ("Stand 15.02.2026", None),
        ("gültig bis 15.02.2029", None),
    ]);
}

#[test]
fn a_day_behind_a_preposition_beats_an_earlier_one() {
    let text = "Deine Bestellung vom 29.12. bitte bis 05.01. bezahlen";

    assert_eq!(deadline(text, SENT), Some(date(2027, 1, 5)));
}

#[test]
fn what_is_in_doubt_is_no_date() {
    check(&[
        ("", None),
        ("Guten Morgen", None),
        ("morgen ist auch noch ein Tag", None),
        ("Freitag war schön", None),
        // The weekday of the mail itself: today or in a week.
        ("bis Montag", None),
        ("Kapitel 2.1. und Version 3.4", None),
        ("192.168.1.1", None),
        ("am 30.02.", None),
        // Long past, and too far ahead to be meant.
        ("am 20.11.", None),
        ("you may see 100 of them", None),
    ]);
}

#[test]
fn a_leap_day_is_found_only_where_it_exists() {
    assert_eq!(
        deadline("bis 29.02.", date(2027, 12, 1)),
        Some(date(2028, 2, 29))
    );
    assert_eq!(deadline("bis 29.02.", SENT), None);
}
