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
            Block::Table(table) => {
                let cells = table.rows.iter().flatten();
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

/// The running texts in the order they are drawn, each with whether it is quoted.
fn running<'a>(blocks: &'a [Block], quoted: bool, found: &mut Vec<(bool, &'a Paragraph)>) {
    for block in blocks {
        match block {
            Block::Text(paragraph) => found.push((quoted, paragraph)),
            Block::List { items, .. } => {
                for item in items {
                    running(item, quoted, found);
                }
            }
            Block::Quote(blocks) => running(blocks, true, found),
            Block::Table(table) => {
                let cells = table.rows.iter().flatten();
                cells.for_each(|cell| running(&cell.blocks, quoted, found));
            }
            Block::Frame(cell) => running(&cell.blocks, quoted, found),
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
        let marked = self.marked_paragraphs().into_iter();
        marked.map(|(_, paragraph)| paragraph).collect()
    }

    /// The same paragraphs in the same places, each with whether it quotes an earlier mail.
    pub(crate) fn marked_paragraphs(&self) -> Vec<(bool, &Paragraph)> {
        let mut found = Vec::new();
        running(&self.blocks, false, &mut found);
        found
    }
}
