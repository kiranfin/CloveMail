//! The words of a mail without any looks, for the preview line and the search index.

use super::{Block, Document};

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

impl Document {
    /// Everything a reader would see, one block per line, picture words included.
    #[must_use]
    pub fn text(&self) -> String {
        let mut text = String::new();
        collect(&self.blocks, &mut text);
        text
    }
}
