//! Guards against input made to freeze or crash the reader.

use super::{Block, Document, Paragraph, Span};
use crate::shown_line;

/// Deepest nesting that is read. Real mails stay far below it, and above it the parser gets
/// slow and the walk through the tree could use up the stack.
const MAX_DEPTH: usize = 200;

/// Longest bare text that is kept.
const MAX_BARE: usize = 200_000;

/// Elements that have no end or that close their own kind, so that leaving them open does not
/// nest anything.
const FLAT: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr", "p", "li", "tr", "td", "th", "option", "dt", "dd",
];

/// The name of the element a `<` starts or ends, and whether it ends one.
fn tag(rest: &str) -> Option<(&str, bool)> {
    let (rest, closes) = rest.strip_prefix('/').map_or((rest, false), |r| (r, true));
    let end = rest
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(rest.len());
    let name = &rest[..end];
    name.starts_with(|c: char| c.is_ascii_alphabetic())
        .then_some((name, closes))
}

/// A cheap count of open elements, without building anything.
pub(super) fn too_deep(html: &str) -> bool {
    let mut depth = 0_usize;
    for rest in html.split('<').skip(1) {
        let Some((name, closes)) = tag(rest) else {
            continue;
        };
        if FLAT.iter().any(|flat| name.eq_ignore_ascii_case(flat)) {
            continue;
        }
        if closes {
            depth = depth.saturating_sub(1);
            continue;
        }
        let self_closed = rest
            .split_once('>')
            .is_some_and(|(inside, _)| inside.ends_with('/'));
        depth += usize::from(!self_closed);
        if depth > MAX_DEPTH {
            return true;
        }
    }
    false
}

/// Everything outside of tags, as one paragraph.
pub(super) fn bare_text(html: &str) -> Document {
    let outside = html
        .split('<')
        .enumerate()
        .filter_map(|(at, piece)| match at {
            0 => Some(piece),
            _ => piece.split_once('>').map(|(_, after)| after),
        });
    let mut text = String::new();
    for word in outside.flat_map(str::split_whitespace) {
        if text.len() > MAX_BARE {
            break;
        }
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(word);
    }
    let span = Span {
        text: shown_line(&text).into_owned(),
        ..Span::default()
    };
    let paragraph = Paragraph {
        spans: vec![span],
        ..Paragraph::default()
    };
    Document {
        blocks: vec![Block::Text(paragraph)],
        remote_pictures: 0,
        complete: false,
    }
}
