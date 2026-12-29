//! Names, subjects and preview lines come from strangers and are cleaned once, when they are
//! taken in.

use crate::shown_line;

/// Longest name and subject that are kept, in characters.
const MAX_LINE: usize = 1000;
/// Length of a preview line, in characters.
const PREVIEW: usize = 200;

/// Words with one space between them, at most `limit` characters. Characters that are only
/// there to be unseen are left out.
fn one_line<'a>(words: impl Iterator<Item = &'a str>, limit: usize) -> String {
    let mut line = String::new();
    let mut room = limit;
    for word in words {
        let seen = word.chars().filter(|&c| !is_padding(c)).peekable();
        let mut seen = seen.take(room).peekable();
        if seen.peek().is_none() {
            continue;
        }
        if !line.is_empty() {
            line.push(' ');
            room = room.saturating_sub(1);
        }
        for c in seen.take(room) {
            line.push(c);
            room -= 1;
        }
        if room == 0 {
            break;
        }
    }
    shown_line(&line).trim_end().to_owned()
}

/// Invisible characters newsletters fill their preview line with.
fn is_padding(c: char) -> bool {
    matches!(
        c,
        '\u{ad}' | '\u{34f}' | '\u{200b}' | '\u{2060}' | '\u{feff}'
    )
}

/// A subject on one line. Empty if there is none.
#[must_use]
pub fn clean_subject(subject: &str) -> String {
    one_line(subject.split_whitespace(), MAX_LINE)
}

/// A name of a person or an account on one line, without quotes around it.
#[must_use]
pub fn clean_name(name: &str) -> String {
    let name = name.trim().trim_matches(['"', '\'']);
    one_line(name.split_whitespace(), MAX_LINE)
}

/// The first words of a text, for the line below the subject. Quoted lines of earlier mails
/// say nothing new and are left out.
#[must_use]
pub fn preview(text: &str) -> String {
    let own = text
        .lines()
        .filter(|line| !line.trim_start().starts_with('>'));
    one_line(own.flat_map(str::split_whitespace), PREVIEW)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_subject_becomes_one_line_without_tricks() {
        assert_eq!(clean_subject("  Re:\r\n\t your   order "), "Re: your order");
        assert_eq!(clean_subject("cod\u{202e}fdp"), "cod\u{fffd}fdp");
        assert_eq!(clean_subject(" \u{200b} "), "");
        assert_eq!(clean_subject(&"ä".repeat(5000)).chars().count(), MAX_LINE);
    }

    #[test]
    fn a_name_loses_its_quotes() {
        assert_eq!(clean_name(" 'Doe, Jo' "), "Doe, Jo");
    }

    #[test]
    fn a_preview_skips_quotes_and_padding_and_stops_in_time() {
        let text = "Hello \u{34f}\u{ad} there\n> old words\n  >> older\nbye";
        assert_eq!(preview(text), "Hello there bye");

        let long = preview(&"word ".repeat(100));
        assert!(
            long.chars().count() <= PREVIEW && long.ends_with("word"),
            "{long}"
        );
    }
}
