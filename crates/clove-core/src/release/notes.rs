//! Release notes as `CHANGELOG.md` writes them: paragraphs, hyphen lists, inline code and
//! links. They come from the net, so nothing else is understood, nothing is ever loaded for
//! them and only so much of them is read.

use std::ops::Range;

/// How much of the notes is read. A section of our changelog stays well below this.
const MOST_CHARS: usize = 16_000;
/// How many paragraphs and points are shown.
const MOST_BLOCKS: usize = 100;

/// A paragraph or a point of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteBlock {
    /// Whether it is a point of a list.
    pub point: bool,
    /// Its words, without the marks around them.
    pub text: String,
    /// The places in `text` that are code.
    pub code: Vec<Range<usize>>,
}

/// The blocks of release notes. A line that follows another one goes on with it.
#[must_use]
pub fn release_notes(text: &str) -> Vec<NoteBlock> {
    let read = match text.char_indices().nth(MOST_CHARS) {
        Some((end, _)) => &text[..end],
        None => text,
    };
    let mut blocks: Vec<(bool, String)> = Vec::new();
    let mut open = false;
    for line in read.lines().map(str::trim) {
        if line.is_empty() {
            open = false;
        } else if let Some(point) = line.strip_prefix("- ") {
            blocks.push((true, point.to_owned()));
            open = true;
        } else if let Some((_, words)) = blocks.last_mut().filter(|_| open) {
            words.push(' ');
            words.push_str(line);
        } else {
            blocks.push((false, line.to_owned()));
            open = true;
        }
    }
    let blocks = blocks.into_iter().take(MOST_BLOCKS);
    blocks
        .map(|(point, words)| {
            let (text, code) = inline(&words);
            NoteBlock { point, text, code }
        })
        .collect()
}

/// Takes the marks of code and links out of `words` and says where code stood.
fn inline(words: &str) -> (String, Vec<Range<usize>>) {
    let mut text = String::with_capacity(words.len());
    let mut code = Vec::new();
    let mut rest = words;
    while let Some(at) = rest.find(['`', '[']) {
        text.push_str(&rest[..at]);
        rest = &rest[at..];
        if let Some((inside, after)) = code_span(rest) {
            let from = text.len();
            text.push_str(inside);
            code.push(from..text.len());
            rest = after;
        } else if let Some((label, after)) = link(rest) {
            text.push_str(label);
            rest = after;
        } else {
            // A lone mark is just a letter. Both marks are one byte long.
            text.push_str(&rest[..1]);
            rest = &rest[1..];
        }
    }
    text.push_str(rest);
    (text, code)
}

fn code_span(from: &str) -> Option<(&str, &str)> {
    from.strip_prefix('`')?.split_once('`')
}

/// The words of `[words](address)`. The address is dropped, nothing in notes is followed.
fn link(from: &str) -> Option<(&str, &str)> {
    let (label, rest) = from.strip_prefix('[')?.split_once("](")?;
    let (_, after) = rest.split_once(')')?;
    (!label.contains(']')).then_some((label, after))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paragraphs_and_points_go_on_over_lines() {
        let notes = release_notes("Polish before\n1.0.0.\n\n- One\n  and more.\n- Two\n");

        let said: Vec<_> = notes.iter().map(|b| (b.point, b.text.as_str())).collect();
        let wanted = [
            (false, "Polish before 1.0.0."),
            (true, "One and more."),
            (true, "Two"),
        ];
        assert_eq!(said, wanted);
    }

    #[test]
    fn code_is_marked_and_the_address_of_a_link_is_dropped() {
        let notes = release_notes("Press `F1`, [read](https://example.test/x) [or not");

        assert_eq!(notes[0].text, "Press F1, read [or not");
        assert_eq!(&notes[0].text[notes[0].code[0].clone()], "F1");
    }

    #[test]
    fn only_so_much_is_read() {
        assert_eq!(release_notes(&"- a\n".repeat(500)).len(), MOST_BLOCKS);
        let long = release_notes(&"ß".repeat(MOST_CHARS + 50));
        assert_eq!(long[0].text.chars().count(), MOST_CHARS);
    }
}
