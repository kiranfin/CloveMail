//! Guards against input made to freeze or crash the reader.

use std::time::{Duration, Instant};

use html5ever::{ParseOpts, parse_document, tendril::TendrilSink as _};
use markup5ever_rcdom::RcDom;

use super::{Block, Document, Paragraph, Span};
use crate::shown_line;

/// Deepest nesting that is walked through. Real mails stay far below it, and without an end
/// the walk would use up the stack.
pub(super) const MAX_DEPTH: usize = 200;

/// Longest HTML that is parsed, in bytes. Pictures written into it count too.
const MAX_SOURCE: usize = 4 * 1024 * 1024;

/// The parser is fed in pieces of this size, so that the time can be looked at in between.
const PIECE: usize = 4096;

/// How long parsing one mail may take. Some inputs make the parser slow without end, such as
/// endless nesting or a tag with a hundred thousand attributes. Telling them by their look
/// can be fooled, the clock cannot.
const PATIENCE: Duration = Duration::from_secs(2);

/// Longest bare text that is kept.
const MAX_BARE: usize = 200_000;

/// The tree of a mail, or `None` if it is too large or too slow to read.
pub(super) fn tree(html: &str) -> Option<RcDom> {
    if html.len() > MAX_SOURCE {
        return None;
    }
    let mut parser = parse_document(RcDom::default(), ParseOpts::default());
    let started = Instant::now();
    let mut rest = html;
    while !rest.is_empty() {
        let mut end = PIECE.min(rest.len());
        while !rest.is_char_boundary(end) {
            end += 1;
        }
        let (piece, after) = rest.split_at(end);
        parser.process(piece.into());
        rest = after;
        if started.elapsed() > PATIENCE {
            return None;
        }
    }
    Some(parser.finish())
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
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(word);
        if text.len() > MAX_BARE {
            break;
        }
    }
    let mut end = text.len().min(MAX_BARE);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text.truncate(end);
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
