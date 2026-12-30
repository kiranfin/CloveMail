//! What of a mail was newly written, and what it says to the reader.

/// How much of a mail is read, in characters. It bounds the work for a huge one.
const READ: usize = 4000;
/// How many lines at the start may name a deadline.
const FIRST_LINES: usize = 10;

/// Ways of writing that nobody reads answers.
const NO_REPLY: [&str; 7] = [
    "noreply",
    "no-reply",
    "no_reply",
    "donotreply",
    "do-not-reply",
    "nicht-antworten",
    "keine-antwort",
];
/// Words that speak to the reader, in any case of letters.
const YOU: [&str; 14] = [
    "du", "dir", "dich", "dein", "deine", "ihr", "euch", "euer", "eure", "you", "your", "u",
    "yours", "deinen",
];
/// The formal ones, which in small letters mean "she" or "they".
const FORMAL: [&str; 4] = ["Sie", "Ihnen", "Ihr", "Ihre"];

pub(crate) fn is_no_reply(address: &str) -> bool {
    let local = address.split('@').next().unwrap_or_default();
    let local = local.to_ascii_lowercase();
    NO_REPLY.iter().any(|mark| local.contains(mark))
}

/// The words of a line, as they are.
pub(crate) fn words(line: &str) -> impl Iterator<Item = &str> {
    line.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
}

/// Where a quoted mail or the signature begins.
fn ends_here(line: &str) -> bool {
    // "Am 1. Mai schrieb Jo:" names the writer behind the verb, "On … Jo wrote:" before it.
    let quote_head = (line.starts_with("Am ") && line.contains(" schrieb") && line.ends_with(':'))
        || (line.starts_with("On ") && line.ends_with("wrote:"))
        || line.starts_with("-----");
    line == "--" || quote_head
}

/// What the sender wrote this time: without quoted lines, quoted mails and the signature.
pub(super) fn new_text(text: &str) -> String {
    let lines = text.lines().map(str::trim);
    let lines = lines.take_while(|line| !ends_here(line));
    let own = lines.filter(|line| !line.starts_with('>'));
    let own: Vec<&str> = own.collect();
    own.join("\n").chars().take(READ).collect()
}

pub(super) fn first_lines(text: &str) -> String {
    let lines = text.lines().filter(|line| !line.is_empty());
    lines.take(FIRST_LINES).collect::<Vec<_>>().join("\n")
}

/// The sentences of `text`. A full stop after a number, as in "am 12. Januar", ends none.
fn sentences(text: &str) -> impl Iterator<Item = &str> {
    let mut before = ' ';
    let ends = move |c: char| {
        let stop = c == '.' && !before.is_ascii_digit();
        let paragraph = c == '\n' && before == '\n';
        before = c;
        stop || paragraph || c == '!' || c == '?'
    };
    text.split_inclusive(ends)
}

/// Whether a question in `text` speaks to the reader.
pub(super) fn asks_the_reader(text: &str) -> bool {
    let speaks = |sentence: &str| {
        words(sentence)
            .any(|word| FORMAL.contains(&word) || YOU.contains(&word.to_lowercase().as_str()))
    };
    sentences(text).any(|sentence| sentence.ends_with('?') && speaks(sentence))
}
