//! Where typed words stand in a text, so that they can be marked. Letter case and accents do
//! not matter, as in the full text index.

use std::ops::Range;

use super::SearchQuery;

/// More marks than anybody steps through. It bounds the work for a text made to be slow.
const MOST: usize = 2000;

/// Where a match may begin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At {
    /// Only where a word begins, as the search finds mails.
    WordStart,
    /// Anywhere, as looking through one open mail does.
    Anywhere,
}

/// A letter without its accent, for the letters of European languages.
const fn plain(c: char) -> char {
    match c {
        'à'..='å' | 'ā' | 'ă' | 'ą' => 'a',
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => 'c',
        'ď' => 'd',
        'è'..='ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => 'e',
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => 'g',
        'ĥ' => 'h',
        'ì'..='ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' => 'i',
        'ĵ' => 'j',
        'ķ' => 'k',
        'ĺ' | 'ļ' | 'ľ' => 'l',
        'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
        'ò'..='ö' | 'ō' | 'ŏ' | 'ő' => 'o',
        'ŕ' | 'ŗ' | 'ř' => 'r',
        'ś' | 'ŝ' | 'ş' | 'š' => 's',
        'ţ' | 'ť' => 't',
        'ù'..='ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => 'u',
        'ŵ' => 'w',
        'ý' | 'ÿ' | 'ŷ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        other => other,
    }
}

/// An accent that is written after its letter.
const fn combining(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}')
}

/// One letter of a text as it is compared, and the bytes it has there.
struct Letter {
    seen: char,
    at: Range<usize>,
}

fn letters(text: &str) -> Vec<Letter> {
    let mut letters: Vec<Letter> = Vec::new();
    for (start, c) in text.char_indices() {
        let end = start + c.len_utf8();
        match letters.last_mut() {
            // It belongs to the letter before.
            Some(last) if combining(c) => last.at.end = end,
            _ => letters.push(Letter {
                seen: plain(c.to_lowercase().next().unwrap_or(c)),
                at: start..end,
            }),
        }
    }
    letters
}

/// Where any of `words` stands in `text`: byte ranges, in order and without overlaps.
#[must_use]
pub fn occurrences<S: AsRef<str>>(text: &str, words: &[S], at: At) -> Vec<Range<usize>> {
    let needles: Vec<Vec<char>> = words
        .iter()
        .map(|word| letters(word.as_ref()).iter().map(|l| l.seen).collect())
        .filter(|needle: &Vec<char>| !needle.is_empty())
        .collect();
    if needles.is_empty() {
        return Vec::new();
    }
    let text = letters(text);
    let mut found = Vec::new();
    let mut from = 0;
    while from < text.len() && found.len() < MOST {
        let begins = at == At::Anywhere || from == 0 || !text[from - 1].seen.is_alphanumeric();
        let fits = |needle: &&Vec<char>| {
            let here = text.get(from..from + needle.len());
            here.is_some_and(|here| here.iter().map(|l| l.seen).eq(needle.iter().copied()))
        };
        let longest = needles.iter().filter(fits).map(Vec::len).max();
        match longest.filter(|_| begins) {
            Some(length) => {
                found.push(text[from].at.start..text[from + length - 1].at.end);
                from += length;
            }
            None => from += 1,
        }
    }
    found
}

impl SearchQuery {
    /// The words to mark in what is in `field`: those looked for there, and those looked
    /// for anywhere.
    #[must_use]
    pub fn marked_in(&self, field: super::Field) -> Vec<String> {
        let terms = self.terms.iter();
        let here = terms.filter(|term| term.field == field || term.field == super::Field::Anywhere);
        here.flat_map(|term| term.text.split(|c: char| !c.is_alphanumeric()))
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::Field;

    fn marked(text: &str, words: &[&str], at: At) -> Vec<String> {
        let found = occurrences(text, words, at);
        found.into_iter().map(|r| text[r].to_owned()).collect()
    }

    #[test]
    fn case_and_accents_do_not_matter_and_the_ranges_fit_the_text() {
        let text = "Zürich, ZURICH und Zu\u{308}rich";

        let found = marked(text, &["zurich"], At::WordStart);

        assert_eq!(found, ["Zürich", "ZURICH", "Zu\u{308}rich"]);
    }

    #[test]
    fn the_search_marks_beginnings_of_words_and_the_mail_every_place() {
        let text = "Telefonrechnung, Rechnung";

        assert_eq!(marked(text, &["rech"], At::WordStart), ["Rech"]);
        assert_eq!(marked(text, &["rech"], At::Anywhere), ["rech", "Rech"]);
    }

    #[test]
    fn overlapping_words_are_marked_once_and_nothing_marks_nothing() {
        assert_eq!(
            marked("Verona", &["ver", "verona"], At::WordStart),
            ["Verona"]
        );
        assert_eq!(marked("aaaa", &["aa"], At::Anywhere), ["aa", "aa"]);
        assert_eq!(
            marked("abc", &["", "  "], At::Anywhere),
            Vec::<String>::new()
        );
        assert_eq!(marked("", &["a"], At::Anywhere), Vec::<String>::new());
    }

    #[test]
    fn a_field_marks_its_own_words_and_those_for_anywhere() {
        let query = SearchQuery::parse("verona von:anna betreff:\"neue karte\"");

        assert_eq!(query.marked_in(Field::Sender), ["verona", "anna"]);
        assert_eq!(query.marked_in(Field::Subject), ["verona", "neue", "karte"]);
        assert_eq!(query.marked_in(Field::Anywhere), ["verona"]);
    }
}
