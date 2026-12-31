//! Which pictures of a mail lie on a server.

use std::collections::BTreeSet;

use super::{Block, Document, PictureSource, visit};

impl Document {
    /// The addresses of the pictures on servers, each once. Asking for one of them is for
    /// the reader to decide.
    #[must_use]
    pub fn remote_sources(&self) -> Vec<String> {
        let mut found = BTreeSet::new();
        visit::each(&self.blocks, &mut |block| {
            if let Block::Picture(picture) = block
                && let PictureSource::Remote(address) = &picture.source
            {
                found.insert(address.clone());
            }
        });
        found.into_iter().collect()
    }
}
