//! Text from outside, cleaned before a component draws it.

use std::borrow::Cow;

use clove_core::{shown_line, shown_text};
use gpui_kit::SharedString;

/// A line as it is drawn, whoever wrote it.
pub(super) fn shown(line: SharedString) -> SharedString {
    let changed = owned(shown_line(&line));
    changed.unwrap_or(line)
}

/// Like [`shown`], for text of several lines.
pub(super) fn shown_lines(text: SharedString) -> SharedString {
    let changed = owned(shown_text(&text));
    changed.unwrap_or(text)
}

fn owned(cleaned: Cow<'_, str>) -> Option<SharedString> {
    match cleaned {
        Cow::Borrowed(_) => None,
        Cow::Owned(changed) => Some(changed.into()),
    }
}
