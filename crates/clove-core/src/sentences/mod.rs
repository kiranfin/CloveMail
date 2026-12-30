//! Where the sentences of a text begin and end, in German and English. One splitter for all
//! rules that read sentences, so that "Dr. Seidel" is nowhere cut in two.

use crate::dates::month;

/// Abbreviations that never end a sentence. Single letters and "z.B." are known by their form.
const ABBREVIATIONS: [&str; 26] = [
    "bzgl", "bzw", "ca", "dr", "evtl", "exkl", "fr", "gem", "ggf", "hr", "inkl", "mr", "mrs", "nr",
    "prof", "sog", "st", "str", "tel", "vgl", "vs", "zzgl", "freundl", "insg", "med", "zi",
];
/// Abbreviations that also end sentences: they do if a capital letter follows.
const CLOSING_ABBREVIATIONS: [&str; 10] = [
    "abs", "art", "co", "etc", "max", "min", "mind", "no", "std", "usw",
];
/// Marks that may stand behind the end of a sentence and still belong to it.
pub(crate) const CLOSERS: [char; 7] = ['"', '\'', ')', ']', '“', '”', '»'];
/// Marks that may stand in front of a word.
const OPENERS: [char; 6] = ['"', '\'', '(', '[', '„', '«'];

/// The sentences of `text`, each a piece of it as written. A single line break stays inside
/// its sentence, since plain text mails wrap their lines. An empty line or the entry of a list
/// ends one.
pub(crate) fn split(text: &str) -> impl Iterator<Item = &str> {
    let sentences = blocks(text).into_iter().flat_map(in_block);
    sentences.map(str::trim).filter(|one| !one.is_empty())
}

/// The stretches of `text` that no sentence reaches across.
fn blocks(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let (mut start, mut at) = (0, 0);
    for line in text.split_inclusive('\n') {
        if line.trim().is_empty() || is_entry(line.trim_start()) {
            found.push(&text[start..at]);
            start = at;
        }
        at += line.len();
    }
    found.push(&text[start..]);
    found
}

/// Whether a line starts the entry of a list that was typed as text.
fn is_entry(line: &str) -> bool {
    let Some((mark, rest)) = line.split_once(' ') else {
        return false;
    };
    if ["-", "*", "•", "–"].contains(&mark) {
        return true;
    }
    let number = mark.strip_suffix(['.', ')']).unwrap_or_default();
    let numbered = (1..=2).contains(&number.len()) && number.chars().all(|c| c.is_ascii_digit());
    // A wrapped line may begin with a day, as in "1. März".
    let word = rest.split_whitespace().next().unwrap_or_default();
    let word = word.trim_matches(|c: char| !c.is_alphabetic());
    let day = month(&word.to_lowercase()).is_some();
    numbered && !day
}

fn in_block(block: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut start = 0;
    for (at, mark) in block.match_indices(['.', '!', '?', '…']) {
        let behind = block[at + mark.len()..].trim_start_matches(CLOSERS);
        let apart = behind.chars().next().is_none_or(char::is_whitespace);
        if apart && (mark != "." || stop_ends(&block[..at], behind)) {
            let end = block.len() - behind.len();
            found.push(&block[start..end]);
            start = end;
        }
    }
    found.push(&block[start..]);
    found
}

/// Whether the full stop behind `before` ends its sentence, which `behind` follows.
fn stop_ends(before: &str, behind: &str) -> bool {
    let word = before
        .rsplit(char::is_whitespace)
        .next()
        .unwrap_or_default();
    let word = word.trim_start_matches(OPENERS).to_lowercase();
    let next = behind
        .trim_start()
        .trim_start_matches(OPENERS)
        .chars()
        .next();
    let capital_or_nothing = next.is_none_or(char::is_uppercase);
    if word.ends_with(|c: char| c.is_ascii_digit()) {
        return is_date(&word) && capital_or_nothing;
    }
    if CLOSING_ABBREVIATIONS.contains(&word.as_str()) {
        return capital_or_nothing;
    }
    let letters = word.split('.').all(|part| part.chars().count() == 1);
    !letters && !ABBREVIATIONS.contains(&word.as_str())
}

/// Whether `word` is a day with its month, as `31.01` or `31.01.2027`. Another number with a
/// full stop counts something, as in "am 12. Januar".
fn is_date(word: &str) -> bool {
    let parts: Vec<Option<u16>> = word.split('.').map(|part| part.parse().ok()).collect();
    matches!(
        parts.as_slice(),
        [Some(1..=31), Some(1..=12)] | [Some(1..=31), Some(1..=12), Some(_)]
    )
}

#[cfg(test)]
mod tests;
