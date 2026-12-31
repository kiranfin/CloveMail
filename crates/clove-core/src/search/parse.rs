//! Cutting the typed line into words and filters. Anything can be typed, so no input is an
//! error, and very long input is cut off.

use std::ops::Range;

use super::{Chip, Day, Field, SearchQuery, Term};

/// Characters of the input that are read. More is not typed, only pasted by accident.
const MAX_INPUT: usize = 1000;
/// Words that are searched. The index refuses expressions that grow too deep.
const MAX_TERMS: usize = 32;

/// One piece between spaces, with the filter name before its colon.
struct Piece {
    key: Option<String>,
    value: String,
    /// Where it stands in what was typed, the space behind it included.
    at: Range<usize>,
    /// A space follows, so it is not being typed any more.
    closed: bool,
}

impl Piece {
    fn empty(from: usize) -> Self {
        Self {
            key: None,
            value: String::new(),
            at: from..from,
            closed: false,
        }
    }
}

/// Cuts at spaces, but not inside quotes. A quote that is never closed runs to the end.
fn pieces(typed: &str) -> Vec<Piece> {
    let mut found = Vec::new();
    let mut piece = Piece::empty(0);
    let mut quoted = false;
    let mut had_quote = false;
    for (start, c) in typed.char_indices().take(MAX_INPUT) {
        let end = start + c.len_utf8();
        piece.at.end = end;
        match c {
            '"' => {
                quoted = !quoted;
                had_quote = true;
            }
            ':' if !had_quote && piece.key.is_none() => {
                piece.key = Some(std::mem::take(&mut piece.value));
            }
            c if c.is_control() || (c.is_whitespace() && !quoted) => {
                if quoted {
                    piece.value.push(' ');
                    continue;
                }
                piece.closed = true;
                found.push(std::mem::replace(&mut piece, Piece::empty(end)));
                had_quote = false;
            }
            c => piece.value.push(c),
        }
    }
    found.push(piece);
    found
}

/// Adds a word, unless the index would see nothing in it: an empty phrase finds no mail.
fn add_term(query: &mut SearchQuery, field: Field, text: &str) {
    let text = text.trim();
    if query.terms.len() < MAX_TERMS && text.chars().any(char::is_alphanumeric) {
        query.terms.push(Term {
            field,
            text: text.to_owned(),
        });
    }
}

/// The filter of this name with this value, if there is one.
fn chip(key: &str, value: &str) -> Option<Chip> {
    let word = value.to_lowercase();
    let text = || {
        let text = value.trim().to_owned();
        text.chars().any(char::is_alphanumeric).then_some(text)
    };
    match key.to_lowercase().as_str() {
        "von" | "from" => text().map(Chip::Sender),
        "an" | "to" => text().map(Chip::Recipients),
        "betreff" | "subject" => text().map(Chip::Subject),
        "hat" | "has" if matches!(word.as_str(), "anhang" | "attachment") => Some(Chip::Attachment),
        "ist" | "is" if matches!(word.as_str(), "ungelesen" | "unread") => Some(Chip::Unread),
        "ordner" | "folder" => text().map(Chip::Folder),
        "nach" | "after" => Day::parse(value).map(Chip::After),
        "vor" | "before" => Day::parse(value).map(Chip::Before),
        _ => None,
    }
}

pub(super) fn add(query: &mut SearchQuery, chip: &Chip) {
    match chip {
        Chip::Sender(text) => add_term(query, Field::Sender, text),
        Chip::Recipients(text) => add_term(query, Field::Recipients, text),
        Chip::Subject(text) => add_term(query, Field::Subject, text),
        Chip::Attachment => query.attachment = true,
        Chip::Unread => query.unread = true,
        Chip::Folder(name) => query.folder = Some(name.clone()),
        Chip::After(day) => query.from_day = Some(*day),
        Chip::Before(day) => query.before_day = Some(*day),
    }
}

pub(super) fn query(typed: &str) -> SearchQuery {
    let mut query = SearchQuery::default();
    for piece in pieces(typed) {
        match piece.key {
            None => add_term(&mut query, Field::Anywhere, &piece.value),
            // A filter that is still being typed asks for nothing yet.
            Some(key) if piece.value.is_empty() && is_filter(&key) => {}
            Some(key) => {
                if let Some(chip) = chip(&key, &piece.value) {
                    add(&mut query, &chip);
                } else {
                    let whole = format!("{key}:{}", piece.value);
                    add_term(&mut query, Field::Anywhere, &whole);
                }
            }
        }
    }
    query
}

/// The filters that are typed to the end, and what was typed without them.
pub(super) fn take_chips(typed: &str) -> (Vec<Chip>, String) {
    let (mut chips, mut rest) = (Vec::new(), String::new());
    let mut kept = 0;
    for piece in pieces(typed).iter().filter(|piece| piece.closed) {
        let key = piece.key.as_deref();
        if let Some(chip) = key.and_then(|key| chip(key, &piece.value)) {
            chips.push(chip);
            rest.push_str(&typed[kept..piece.at.start]);
            kept = piece.at.end;
        }
    }
    rest.push_str(&typed[kept..]);
    (chips, rest)
}

fn is_filter(key: &str) -> bool {
    const NAMES: [&str; 16] = [
        "von", "from", "an", "to", "betreff", "subject", "hat", "has", "ist", "is", "ordner",
        "folder", "nach", "after", "vor", "before",
    ];
    NAMES.contains(&key.to_lowercase().as_str())
}
