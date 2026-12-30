//! The words of a mail without any looks, for the preview line and the search index.

use super::{Block, Document, Paragraph, parse};

/// The words of a body as a reader would see them: its plain text, or else those of its HTML.
#[must_use]
pub fn readable(text: Option<&str>, html: Option<&str>) -> String {
    match (text, html) {
        (Some(text), _) => text.to_owned(),
        (None, Some(html)) => parse(html).text(),
        (None, None) => String::new(),
    }
}

fn collect(blocks: &[Block], text: &mut String) {
    for block in blocks {
        match block {
            Block::Text(paragraph) => {
                paragraph.spans.iter().for_each(|s| text.push_str(&s.text));
            }
            Block::List { items, .. } => items.iter().for_each(|item| collect(item, text)),
            Block::Quote(blocks) => collect(blocks, text),
            Block::Table(rows) => {
                let cells = rows.iter().flatten();
                cells.for_each(|cell| collect(&cell.blocks, text));
            }
            Block::Frame(cell) => collect(&cell.blocks, text),
            Block::Picture(picture) => text.push_str(&picture.alt),
            Block::Button(button) => text.push_str(&button.label),
            Block::Rule => {}
        }
        if !text.ends_with('\n') {
            text.push('\n');
        }
    }
}

/// The running texts in the order they are drawn.
fn running<'a>(blocks: &'a [Block], found: &mut Vec<&'a Paragraph>) {
    for block in blocks {
        match block {
            Block::Text(paragraph) => found.push(paragraph),
            Block::List { items, .. } => items.iter().for_each(|item| running(item, found)),
            Block::Quote(blocks) => running(blocks, found),
            Block::Table(rows) => {
                let cells = rows.iter().flatten();
                cells.for_each(|cell| running(&cell.blocks, found));
            }
            Block::Frame(cell) => running(&cell.blocks, found),
            Block::Picture(_) | Block::Button(_) | Block::Rule => {}
        }
    }
}

impl Paragraph {
    /// Its words without their looks.
    #[must_use]
    pub fn text(&self) -> String {
        self.spans.iter().map(|span| span.text.as_str()).collect()
    }
}

impl Document {
    /// Everything a reader would see, one block per line, picture words included.
    #[must_use]
    pub fn text(&self) -> String {
        let mut text = String::new();
        collect(&self.blocks, &mut text);
        text
    }

    /// The paragraphs of running text, top to bottom, in which words can be looked for.
    #[must_use]
    pub fn paragraphs(&self) -> Vec<&Paragraph> {
        let mut found = Vec::new();
        running(&self.blocks, &mut found);
        found
    }
}
