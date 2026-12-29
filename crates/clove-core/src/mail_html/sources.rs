//! Which pictures of a mail lie on a server.

use std::collections::BTreeSet;

use super::{Block, Document, PictureSource};

fn collect(blocks: &[Block], found: &mut BTreeSet<String>) {
    for block in blocks {
        match block {
            Block::List { items, .. } => items.iter().for_each(|item| collect(item, found)),
            Block::Quote(blocks) => collect(blocks, found),
            Block::Table(rows) => {
                let cells = rows.iter().flatten();
                cells.for_each(|cell| collect(&cell.blocks, found));
            }
            Block::Frame(cell) => collect(&cell.blocks, found),
            Block::Picture(picture) => {
                if let PictureSource::Remote(address) = &picture.source {
                    found.insert(address.clone());
                }
            }
            Block::Text(_) | Block::Button(_) | Block::Rule => {}
        }
    }
}

impl Document {
    /// The addresses of the pictures on servers, each once. Asking for one of them is for
    /// the reader to decide.
    #[must_use]
    pub fn remote_sources(&self) -> Vec<String> {
        let mut found = BTreeSet::new();
        collect(&self.blocks, &mut found);
        found.into_iter().collect()
    }
}
