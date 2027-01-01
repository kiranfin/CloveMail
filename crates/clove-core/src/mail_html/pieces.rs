//! Pictures and buttons, the blocks that are more than text.

use markup5ever_rcdom::Handle;

use super::{
    Block, Button, Picture, PictureSource,
    element::attribute,
    inline::Flow,
    style::{self, Style},
    walk::Walker,
};

/// Longest words that stand for a picture, in characters.
const MAX_ALT: usize = 1000;

impl Walker {
    pub(super) fn picture(&mut self, node: &Handle, style: &Style, flow: &mut Flow) {
        let size = |name: &str| {
            let written = style.get(name).and_then(style::pixels);
            written.or_else(|| attribute(node, name).and_then(|v| style::pixels(&v)))
        };
        let (width, height) = (size("width"), size("height"));
        // Pixels that only tell the sender about the opening.
        if width.is_some_and(|w| w <= 2) || height.is_some_and(|h| h <= 2) {
            return;
        }
        let alt = attribute(node, "alt").unwrap_or_default();
        let alt: String = alt.trim().chars().take(MAX_ALT).collect();
        let alt = crate::shown_line(&alt).into_owned();
        let source = attribute(node, "src").and_then(|src| PictureSource::of(&src));
        let Some(source) = source else {
            self.words(&format!(" {alt} "), flow);
            return;
        };
        let remote = matches!(source, PictureSource::Remote(_));
        let picture = Picture {
            source,
            alt,
            width,
            height,
            link: self.link(),
        };
        self.count_remote(remote);
        self.add(Block::Picture(picture), flow);
    }

    pub(super) fn button(&mut self, node: &Handle, style: &Style, flow: &mut Flow) {
        let fill = self.frame(node, style).background;
        let mut inner = Flow::default();
        self.children(node, &mut inner);
        let label = plain_text(&inner.finish());
        let (Some(fill), Some(link), false) = (fill, self.link(), label.is_empty()) else {
            self.children(node, flow);
            return;
        };
        let (color, align) = self.ink_and_align();
        let button = Button {
            label,
            link,
            fill,
            ink: color,
            align,
        };
        self.add(Block::Button(button), flow);
    }
}

fn plain_text(blocks: &[Block]) -> String {
    let lines = blocks.iter().filter_map(|block| match block {
        Block::Text(paragraph) => Some(paragraph),
        _ => None,
    });
    let text: Vec<&str> = lines
        .flat_map(|paragraph| &paragraph.spans)
        .map(|span| span.text.as_str())
        .collect();
    text.concat().trim().to_owned()
}
