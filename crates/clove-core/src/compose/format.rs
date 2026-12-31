//! What the buttons of the format bar do to the Markdown of a mail.

use std::ops::Range;

/// One button of the format bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// `**words**`
    Bold,
    /// `*words*`
    Italic,
    /// `- ` before every line.
    List,
    /// `[words](https://)`
    Link,
    /// `> ` before every line.
    Quote,
}

/// A change of the text: what replaces a part of it, and what is selected afterwards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    /// The part of the old text that goes, in bytes.
    pub replaced: Range<usize>,
    /// What comes in its place.
    pub with: String,
    /// The selection in the new text, in bytes.
    pub selected: Range<usize>,
}

/// Pasted before the address of a new link.
const LINK_TARGET: &str = "https://";

/// What a button does with the selection `selected` of `text`. A range that does not fit
/// the text is taken as the cursor at its end.
#[must_use]
pub fn format(text: &str, selected: Range<usize>, button: Format) -> Edit {
    let fits = text.get(selected.clone()).is_some();
    let selected = if fits {
        selected
    } else {
        text.len()..text.len()
    };
    match button {
        Format::Bold => wrapped(text, selected, "**"),
        Format::Italic => wrapped(text, selected, "*"),
        Format::List => prefixed(text, selected, "- "),
        Format::Quote => prefixed(text, selected, "> "),
        Format::Link => link(text, selected),
    }
}

/// Marks around the selection. Spaces at its ends stay outside, or Markdown would not see
/// the marks.
fn wrapped(text: &str, selected: Range<usize>, mark: &str) -> Edit {
    let chosen = &text[selected.clone()];
    let start = selected.start + (chosen.len() - chosen.trim_start().len());
    let inner = chosen.trim();
    let start = if inner.is_empty() {
        selected.start
    } else {
        start
    };
    let inside = start + mark.len();
    Edit {
        replaced: start..start + inner.len(),
        with: format!("{mark}{inner}{mark}"),
        selected: inside..inside + inner.len(),
    }
}

/// The mark before every line the selection touches.
fn prefixed(text: &str, selected: Range<usize>, mark: &str) -> Edit {
    let start = text[..selected.start].rfind('\n').map_or(0, |at| at + 1);
    let end = text[selected.end..].find('\n');
    let end = end.map_or(text.len(), |at| selected.end + at);
    let lines: Vec<String> = text[start..end]
        .split('\n')
        .map(|line| format!("{mark}{line}"))
        .collect();
    let with = lines.join("\n");
    let after = start + with.len();
    let chosen = if selected.is_empty() {
        let cursor = selected.start + mark.len();
        cursor..cursor
    } else {
        start..after
    };
    Edit {
        replaced: start..end,
        with,
        selected: chosen,
    }
}

/// The selected words become the words of a link, and the start of its address is selected.
fn link(text: &str, selected: Range<usize>) -> Edit {
    let words = &text[selected.clone()];
    let target = selected.start + words.len() + "[](".len();
    Edit {
        with: format!("[{words}]({LINK_TARGET})"),
        selected: target..target + LINK_TARGET.len(),
        replaced: selected,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The new text, with the selection between `|`.
    fn done(text: &str, selected: Range<usize>, button: Format) -> String {
        let edit = format(text, selected, button);
        let mut new = text.to_owned();
        new.replace_range(edit.replaced, &edit.with);
        new.insert(edit.selected.end, '|');
        new.insert(edit.selected.start, '|');
        new
    }

    #[test]
    fn marks_go_around_the_words_and_not_their_spaces() {
        assert_eq!(done("a big dog", 1..6, Format::Bold), "a **|big|** dog");
        assert_eq!(done("big", 0..3, Format::Italic), "*|big|*");
        assert_eq!(done("a ", 2..2, Format::Bold), "a **||**");
    }

    #[test]
    fn lists_and_quotes_mark_whole_lines() {
        assert_eq!(
            done("one\ntwo\nthree", 1..5, Format::List),
            "|- one\n- two|\nthree"
        );
        assert_eq!(done("one\ntwo", 5..5, Format::Quote), "one\n> t||wo");
        assert_eq!(done("", 0..0, Format::List), "- ||");
    }

    #[test]
    fn a_link_asks_for_its_address_next() {
        assert_eq!(
            done("see here", 4..8, Format::Link),
            "see [here](|https://|)"
        );
    }

    #[test]
    fn a_selection_that_does_not_fit_counts_as_the_end() {
        assert_eq!(done("ä", 1..1, Format::Bold), "ä**||**");
    }
}
