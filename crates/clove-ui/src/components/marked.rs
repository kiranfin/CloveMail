//! Text with the found words marked.

use std::{ops::Range, rc::Rc};

use clove_core::search::{At, occurrences};
use gpui_kit::{HighlightStyle, Rgba, SharedString, StyledText};

/// How words are looked for in a text, and in which color they are marked.
#[derive(Clone)]
pub struct Finding {
    /// What is looked for.
    pub words: Rc<[String]>,
    /// Where a match may begin.
    pub at: At,
}

impl Default for Finding {
    fn default() -> Self {
        Self {
            words: Rc::from([]),
            at: At::WordStart,
        }
    }
}

impl Finding {
    /// Where the words stand in `text`.
    #[must_use]
    pub fn in_text(&self, text: &str) -> Vec<Range<usize>> {
        occurrences(text, &self.words, self.at)
    }
}

/// The look of a marked word on `color`.
pub(crate) fn mark(color: Rgba) -> HighlightStyle {
    HighlightStyle {
        background_color: Some(color.into()),
        ..HighlightStyle::default()
    }
}

/// `text` with each range on a color of its own.
#[must_use]
pub fn marked_each(text: SharedString, ranges: Vec<(Range<usize>, Rgba)>) -> StyledText {
    let looks = ranges
        .into_iter()
        .map(|(range, color)| (range, mark(color)));
    StyledText::new(text).with_highlights(looks.collect::<Vec<_>>())
}

/// `text` with these ranges on `color`.
pub(crate) fn marked(text: SharedString, ranges: Vec<Range<usize>>, color: Rgba) -> StyledText {
    let looks = ranges.into_iter().map(|range| (range, mark(color)));
    StyledText::new(text).with_highlights(looks.collect::<Vec<_>>())
}
