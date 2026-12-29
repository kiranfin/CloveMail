//! Collects running text and breaks it into blocks.

use super::{Align, Block, Marks, Paragraph, Span};
use crate::shown_line;

/// Blocks in the making: finished ones and the line that is still open.
#[derive(Debug, Default)]
pub(super) struct Flow {
    pub(super) blocks: Vec<Block>,
    open: Paragraph,
}

impl Flow {
    /// Adds text the way HTML reads it: any run of white space is one space, and none starts
    /// a line.
    pub(super) fn words(&mut self, text: &str, marks: &Marks, align: Align) {
        let mut cleaned = String::with_capacity(text.len());
        let mut after_space = self.ends_in_space();
        for c in text.chars() {
            let space = c.is_ascii_whitespace();
            if !(space && after_space) {
                cleaned.push(if space { ' ' } else { c });
            }
            after_space = space;
        }
        self.push(&cleaned, marks, align);
    }

    /// Adds text as it is, for preformatted parts and line breaks.
    pub(super) fn push(&mut self, text: &str, marks: &Marks, align: Align) {
        if text.is_empty() {
            return;
        }
        if self.open.spans.is_empty() {
            self.open.align = align;
        }
        // Line breaks and tabs are kept, everything that misleads is not.
        let text: String = text
            .split('\n')
            .map(|line| shown_line(&line.replace('\t', " ")).into_owned())
            .collect::<Vec<_>>()
            .join("\n");
        match self.open.spans.last_mut() {
            Some(last) if last.marks == *marks => last.text.push_str(&text),
            _ => self.open.spans.push(Span {
                text,
                marks: marks.clone(),
            }),
        }
    }

    fn ends_in_space(&self) -> bool {
        let last = self.open.spans.last();
        last.is_none_or(|span| span.text.ends_with([' ', '\n']))
    }

    /// Ends the open line. Lines that hold nothing to see are dropped.
    pub(super) fn end_line(&mut self) {
        let mut paragraph = std::mem::take(&mut self.open);
        while let Some(last) = paragraph.spans.last_mut() {
            let kept = last.text.trim_end_matches([' ', '\n']).len();
            last.text.truncate(kept);
            if !last.text.is_empty() {
                break;
            }
            paragraph.spans.pop();
        }
        let visible = paragraph
            .spans
            .iter()
            .any(|span| span.text.chars().any(|c| !is_blank(c)));
        if visible {
            self.blocks.push(Block::Text(paragraph));
        }
    }

    /// Marks the open line as a heading.
    pub(super) fn heading(&mut self, level: u8) {
        self.open.heading = level;
    }

    pub(super) fn add(&mut self, block: Block) {
        self.end_line();
        self.blocks.push(block);
    }

    pub(super) fn finish(mut self) -> Vec<Block> {
        self.end_line();
        self.blocks
    }
}

/// Space and the invisible characters newsletters pad their preview line with.
fn is_blank(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            '\u{ad}' | '\u{34f}' | '\u{200b}'..='\u{200d}' | '\u{feff}'
        )
}
