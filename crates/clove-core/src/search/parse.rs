//! Cutting the typed line into words and filters. Anything can be typed, so no input is an
//! error, and very long input is cut off.

use super::{Day, Field, SearchQuery, Term};

/// Characters of the input that are read. More is not typed, only pasted by accident.
const MAX_INPUT: usize = 1000;
/// Words that are searched. The index refuses expressions that grow too deep.
const MAX_TERMS: usize = 32;

/// One piece between spaces, with the filter name before its colon.
struct Piece {
    key: Option<String>,
    value: String,
}

/// Cuts at spaces, but not inside quotes. A quote that is never closed runs to the end.
fn pieces(typed: &str) -> Vec<Piece> {
    let mut found = Vec::new();
    let mut piece = Piece {
        key: None,
        value: String::new(),
    };
    let mut quoted = false;
    let mut had_quote = false;
    for c in typed.chars().take(MAX_INPUT) {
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
                let empty = Piece {
                    key: None,
                    value: String::new(),
                };
                found.push(std::mem::replace(&mut piece, empty));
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

/// Takes a filter over. `false` if there is no filter of this name with this value.
fn filter(query: &mut SearchQuery, key: &str, value: &str) -> bool {
    let word = value.to_lowercase();
    match key.to_lowercase().as_str() {
        "von" | "from" => add_term(query, Field::Sender, value),
        "an" | "to" => add_term(query, Field::Recipients, value),
        "betreff" | "subject" => add_term(query, Field::Subject, value),
        "hat" | "has" if matches!(word.as_str(), "anhang" | "attachment") => {
            query.attachment = true;
        }
        "ist" | "is" if matches!(word.as_str(), "ungelesen" | "unread") => query.unread = true,
        "ordner" | "folder" => {
            query.folder = Some(value.trim().to_owned()).filter(|name| !name.is_empty());
        }
        "nach" | "after" => match Day::parse(value) {
            Some(day) => query.from_day = Some(day),
            None => return false,
        },
        "vor" | "before" => match Day::parse(value) {
            Some(day) => query.before_day = Some(day),
            None => return false,
        },
        _ => return false,
    }
    true
}

pub(super) fn query(typed: &str) -> SearchQuery {
    let mut query = SearchQuery::default();
    for piece in pieces(typed) {
        match piece.key {
            None => add_term(&mut query, Field::Anywhere, &piece.value),
            // A filter that is still being typed asks for nothing yet.
            Some(key) if piece.value.is_empty() && is_filter(&key) => {}
            Some(key) => {
                if !filter(&mut query, &key, &piece.value) {
                    let whole = format!("{key}:{}", piece.value);
                    add_term(&mut query, Field::Anywhere, &whole);
                }
            }
        }
    }
    query
}

fn is_filter(key: &str) -> bool {
    const NAMES: [&str; 16] = [
        "von", "from", "an", "to", "betreff", "subject", "hat", "has", "ist", "is", "ordner",
        "folder", "nach", "after", "vor", "before",
    ];
    NAMES.contains(&key.to_lowercase().as_str())
}
