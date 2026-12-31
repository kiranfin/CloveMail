//! Where a mail leads and how many pictures it shows, for the spam filter.

use super::{Block, Document, visit};

impl Document {
    /// Every link with the words that are shown for it, top to bottom.
    #[must_use]
    pub fn links(&self) -> Vec<(&str, &str)> {
        let mut found = Vec::new();
        visit::each(&self.blocks, &mut |block| match block {
            Block::Text(paragraph) => {
                let linked = paragraph.spans.iter();
                found
                    .extend(linked.filter_map(|span| {
                        Some((span.marks.link.as_deref()?, span.text.as_str()))
                    }));
            }
            Block::Button(button) => found.push((button.link.as_str(), button.label.as_str())),
            _ => {}
        });
        found
    }

    /// How many pictures it shows.
    #[must_use]
    pub fn picture_count(&self) -> usize {
        let mut count = 0;
        visit::each(&self.blocks, &mut |block| {
            count += usize::from(matches!(block, Block::Picture(_)));
        });
        count
    }
}
