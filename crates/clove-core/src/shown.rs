//! Text as it may be drawn. Names, subjects and bodies come from strangers: control characters
//! and marks that turn the direction of writing show as a sign, so that nothing pretends to be
//! something else. Each sign takes as many bytes as what it stands for, so that places in the
//! text stay where they were.

use std::borrow::Cow;

/// Text of one line, such as a name or a subject.
#[must_use]
pub fn shown_line(text: &str) -> Cow<'_, str> {
    signed(text, |c| c.is_control() || misleads(c))
}

/// Text that may run over several lines.
#[must_use]
pub fn shown_text(text: &str) -> Cow<'_, str> {
    signed(text, |c| {
        (c.is_control() && !matches!(c, '\n' | '\r' | '\t')) || misleads(c)
    })
}

/// Marks that break a line or turn the direction of writing without being control characters.
fn misleads(c: char) -> bool {
    matches!(c, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

fn signed(text: &str, breaks: impl Fn(char) -> bool) -> Cow<'_, str> {
    if !text.contains(&breaks) {
        return Cow::Borrowed(text);
    }
    let sign = |c: char| match c.len_utf8() {
        _ if !breaks(c) => c,
        1 => '?',
        2 => '¿',
        _ => '\u{fffd}',
    };
    Cow::Owned(text.chars().map(sign).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_that_turns_the_writing_shows_as_a_sign_of_the_same_length() {
        let sly = "invoice\u{202e}fdp.exe";
        let shown = shown_line(sly);
        assert_eq!(shown, "invoice\u{fffd}fdp.exe");
        assert_eq!(shown.len(), sly.len());
    }

    #[test]
    fn line_breaks_stay_in_text_but_not_in_a_line() {
        assert_eq!(shown_text("a\nb"), "a\nb");
        assert_eq!(shown_line("a\nb"), "a?b");
        assert!(matches!(shown_line("Ünicode ist gut"), Cow::Borrowed(_)));
    }
}
