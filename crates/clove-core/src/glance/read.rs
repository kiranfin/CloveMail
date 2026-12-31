//! Which parts of a mail are read, cut into the sentences that may be shown.

use std::ops::Range;

use crate::{importance::ends_here, mail_html::Document, sentences, shown_line};

/// How much of a mail is read, in characters. It bounds the work for a huge one.
const READ: usize = 20_000;
/// Shorter sentences say too little on their own.
const FEWEST_WORDS: usize = 3;
/// Longer ones are not shown, and none is shortened: the "not" could be in the missing part.
const LONGEST: usize = 300;

/// How a greeting begins.
const GREETINGS: [&str; 9] = [
    "hallo", "hi ", "hey", "liebe", "sehr ", "guten ", "dear", "hello", "mein",
];
/// How a closing line begins.
const CLOSINGS: [&str; 12] = [
    "viele grüße",
    "liebe grüße",
    "mit freundlichen",
    "mit besten",
    "mit freundl",
    "freundliche grüße",
    "herzliche grüße",
    "beste grüße",
    "kind regards",
    "best regards",
    "best wishes",
    "warm regards",
];
/// Words of a paragraph that is small print or tells how to unsubscribe.
const SMALL_PRINT: [&str; 9] = [
    "vertrauliche informationen",
    "vertrauliche und",
    "confidential",
    "intended recipient",
    "abmelden können sie sich jederzeit",
    "vom newsletter abmelden",
    "unsubscribe",
    "sie erhalten diese",
    "you are receiving this",
];

/// A sentence that may be shown, and where it stands.
pub(super) struct Candidate {
    pub paragraph: usize,
    pub range: Range<usize>,
    pub text: String,
}

/// The new text of a mail as far as it is read.
pub(super) struct Read {
    pub candidates: Vec<Candidate>,
    /// How many words it has.
    pub words: usize,
}

/// The part of a paragraph in front of a signature or the head of a quoted mail, and whether
/// there was one.
fn before_the_end(text: &str) -> (&str, bool) {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if ends_here(line.trim()) {
            return (&text[..at], true);
        }
        at += line.len();
    }
    (text, false)
}

fn starts_with_any(line: &str, starts: &[&str]) -> bool {
    let line = line.trim_start().to_lowercase();
    starts.iter().any(|start| line.starts_with(start))
}

/// A sentence without a greeting in front, a closing line behind and the mark of a typed list.
fn bare(sentence: &str) -> &str {
    let mut rest = sentence;
    if let Some((first, behind)) = rest.split_once('\n')
        && first.trim_end().ends_with(',')
        && starts_with_any(first, &GREETINGS)
    {
        rest = behind;
    }
    let mut at = 0;
    for line in rest.split_inclusive('\n') {
        if starts_with_any(line, &CLOSINGS) {
            break;
        }
        at += line.len();
    }
    let rest = rest[..at].trim();
    let marks = ["- ", "* ", "• ", "– "];
    let marked = marks.iter().find_map(|mark| rest.strip_prefix(mark));
    marked.map_or(rest, str::trim_start)
}

fn candidate(paragraph: usize, text: &str, sentence: &str) -> Option<Candidate> {
    let sentence = bare(sentence);
    let words: Vec<&str> = sentence.split_whitespace().collect();
    let joined = words.join(" ");
    if words.len() < FEWEST_WORDS || joined.chars().count() > LONGEST {
        return None;
    }
    // `sentence` is a piece of `text`, so the distance of their starts is its place.
    let start = sentence.as_ptr() as usize - text.as_ptr() as usize;
    Some(Candidate {
        paragraph,
        range: start..start + sentence.len(),
        text: shown_line(&joined).into_owned(),
    })
}

pub(super) fn read(document: &Document) -> Read {
    let mut found = Read {
        candidates: Vec::new(),
        words: 0,
    };
    let mut left = READ;
    let paragraphs = document.marked_paragraphs().into_iter().enumerate();
    for (at, (_, paragraph)) in paragraphs.filter(|(_, (quoted, _))| !quoted) {
        let text = paragraph.text();
        let end = text.char_indices().nth(left).map_or(text.len(), |(i, _)| i);
        left = left.saturating_sub(text[..end].chars().count());
        let (own, ended) = before_the_end(&text[..end]);
        let lower = own.to_lowercase();
        if !SMALL_PRINT.iter().any(|mark| lower.contains(mark)) {
            found.words += own.split_whitespace().count();
            let sentences = sentences::split(own);
            found
                .candidates
                .extend(sentences.filter_map(|one| candidate(at, &text, one)));
        }
        if ended || left == 0 {
            break;
        }
    }
    found
}
