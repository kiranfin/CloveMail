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

    /// Every address it leads to, pictures included, each once and top to bottom.
    #[must_use]
    pub fn targets(&self) -> Vec<&str> {
        let mut found: Vec<&str> = Vec::new();
        visit::each(&self.blocks, &mut |block| {
            let linked: Vec<Option<&str>> = match block {
                Block::Text(paragraph) => {
                    let spans = paragraph.spans.iter();
                    spans.map(|span| span.marks.link.as_deref()).collect()
                }
                Block::Button(button) => vec![Some(button.link.as_str())],
                Block::Picture(picture) => vec![picture.link.as_deref()],
                _ => Vec::new(),
            };
            for link in linked.into_iter().flatten() {
                if !found.contains(&link) {
                    found.push(link);
                }
            }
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

#[cfg(test)]
mod tests {
    use super::super::parse;

    #[test]
    fn every_address_of_texts_buttons_and_pictures_is_a_target_once() {
        let mail = parse(
            "<p><a href=\"https://one.example\">here</a> and \
             <a href=\"https://one.example\">there</a></p>\
             <p><a href=\"https://two.example\"><img src=\"https://x.example/a.png\" \
             alt=\"Offer\" width=\"200\" height=\"80\"></a></p>",
        );

        assert_eq!(
            mail.targets(),
            ["https://one.example", "https://two.example"]
        );
    }
}
