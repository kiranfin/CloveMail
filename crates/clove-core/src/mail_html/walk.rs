//! Goes through the tree of a mail and keeps what is allowed.

use markup5ever_rcdom::{Handle, NodeData};

use super::{
    Align, Block, Button, Cell, Document, Marks, Picture, PictureSource,
    element::{attribute, frame_of, heading_level, marks_of},
    inline::Flow,
    limits::{self, MAX_DEPTH},
    style::{self, Style},
    table::framed,
};

/// More blocks and cells than this and the rest is left out, so that drawing stays quick.
const MAX_BLOCKS: usize = 10_000;

/// More letters than this and the rest is left out, for the same reason.
const MAX_TEXT: usize = 200_000;

/// Longest words that stand for a picture, in characters.
const MAX_ALT: usize = 1000;

/// Never shown, with everything inside.
const DROPPED: &[&str] = &[
    "head", "script", "style", "title", "template", "iframe", "frame", "object", "embed", "applet",
    "svg", "math", "video", "audio", "canvas", "select", "textarea", "input", "noembed",
    "noframes", "map",
];

/// Start a new line before and after.
const LINES: &[&str] = &[
    "p",
    "div",
    "section",
    "article",
    "header",
    "footer",
    "nav",
    "main",
    "aside",
    "figure",
    "figcaption",
    "address",
    "center",
    "form",
    "fieldset",
    "dl",
    "dt",
    "dd",
    "pre",
    "body",
];

/// What the surroundings of a node say about it.
#[derive(Debug, Clone, Default)]
struct Context {
    marks: Marks,
    align: Align,
    preformatted: bool,
}

pub(super) struct Walker {
    context: Context,
    blocks_left: usize,
    text_left: usize,
    depth: usize,
    /// Set once something lies deeper than is walked.
    too_deep: bool,
    remote: usize,
    complete: bool,
}

impl Walker {
    /// Whether no more is taken, which also marks the mail as cut.
    pub(super) fn is_full(&mut self) -> bool {
        self.complete &= self.blocks_left > 0;
        self.blocks_left == 0
    }

    /// A node with everything inside as an area of its own.
    pub(super) fn cell(&mut self, node: &Handle) -> Cell {
        let written = attribute(node, "style").unwrap_or_default();
        let style = Style::of(&written);
        if style.hides() {
            return Cell::default();
        }
        self.blocks_left = self.blocks_left.saturating_sub(1);
        let outer = self.context.clone();
        self.enter("td", node, &style);
        let mut flow = Flow::default();
        self.children(node, &mut flow);
        self.context = outer;
        Cell {
            frame: frame_of(node, &style),
            blocks: flow.finish(),
        }
    }

    /// Takes over what an element says about the text inside.
    fn enter(&mut self, name: &str, node: &Handle, style: &Style) {
        let marks = std::mem::take(&mut self.context.marks);
        self.context.marks = marks_of(name, node, style, marks);
        let align = style
            .get("text-align")
            .and_then(style::align)
            .or_else(|| attribute(node, "align").and_then(|a| style::align(&a)))
            .or((name == "center").then_some(Align::Center));
        // The alignment of a table places the table, not the words in it.
        if name != "table" {
            self.context.align = align.unwrap_or(self.context.align);
        }
        self.context.preformatted |= name == "pre";
    }

    fn children(&mut self, node: &Handle, flow: &mut Flow) {
        for child in node.children.borrow().iter() {
            self.node(child, flow);
        }
    }

    fn node(&mut self, node: &Handle, flow: &mut Flow) {
        if self.depth >= MAX_DEPTH {
            self.too_deep = true;
            return;
        }
        self.depth += 1;
        match &node.data {
            NodeData::Text { contents } => self.text(&contents.borrow(), flow),
            NodeData::Element { name, .. } => self.element(&name.local, node, flow),
            NodeData::Document => self.children(node, flow),
            _ => {}
        }
        self.depth -= 1;
    }

    fn text(&mut self, text: &str, flow: &mut Flow) {
        // Spaces do not count, the source of a newsletter is full of them.
        let letters: usize = text.split_ascii_whitespace().map(str::len).sum();
        if letters > self.text_left {
            self.text_left = 0;
            self.complete = false;
            return;
        }
        self.text_left -= letters;
        let (marks, align) = (&self.context.marks, self.context.align);
        if self.context.preformatted {
            flow.push(text, marks, align);
        } else {
            flow.words(text, marks, align);
        }
    }

    fn element(&mut self, name: &str, node: &Handle, flow: &mut Flow) {
        let written = attribute(node, "style").unwrap_or_default();
        let style = Style::of(&written);
        if DROPPED.contains(&name) || style.hides() || attribute(node, "hidden").is_some() {
            return;
        }
        if self.is_full() {
            return;
        }
        let outer = self.context.clone();
        self.enter(name, node, &style);
        self.content(name, node, &style, flow);
        self.context = outer;
    }

    fn content(&mut self, name: &str, node: &Handle, style: &Style, flow: &mut Flow) {
        match name {
            "br" => flow.push("\n", &self.context.marks, self.context.align),
            "hr" => self.add(Block::Rule, flow),
            "img" => self.picture(node, style, flow),
            "table" => self.wrapped_table(node, style, flow),
            "ul" | "ol" => self.list(name == "ol", node, flow),
            "blockquote" => {
                let blocks = self.cell(node).blocks;
                self.add(Block::Quote(blocks), flow);
            }
            "a" if style.get("background-color").is_some() || style.get("background").is_some() => {
                self.button(node, style, flow);
            }
            _ if heading_level(name).is_some() => {
                flow.end_line();
                flow.heading(heading_level(name).unwrap_or_default());
                self.children(node, flow);
                flow.end_line();
            }
            _ if LINES.contains(&name) => self.lines(node, style, flow),
            _ => self.children(node, flow),
        }
    }

    fn add(&mut self, block: Block, flow: &mut Flow) {
        self.blocks_left = self.blocks_left.saturating_sub(1);
        flow.add(block);
    }

    /// An element on lines of its own, framed if it has looks.
    fn lines(&mut self, node: &Handle, style: &Style, flow: &mut Flow) {
        self.blocks_left = self.blocks_left.saturating_sub(1);
        flow.end_line();
        let frame = frame_of(node, style);
        if frame.is_plain() {
            self.children(node, flow);
            flow.end_line();
            return;
        }
        let mut inner = Flow::default();
        self.children(node, &mut inner);
        let blocks = inner.finish();
        flow.blocks.extend(framed(Cell { frame, blocks }));
    }

    fn wrapped_table(&mut self, node: &Handle, style: &Style, flow: &mut Flow) {
        flow.end_line();
        let blocks = self.table(node);
        let frame = frame_of(node, style);
        for block in framed(Cell { frame, blocks }) {
            self.add(block, flow);
        }
    }

    fn list(&mut self, ordered: bool, node: &Handle, flow: &mut Flow) {
        let children = node.children.borrow().clone();
        let mut items = Vec::new();
        for child in &children {
            if self.is_full() {
                break;
            }
            if matches!(child.data, NodeData::Element { .. }) {
                let blocks = self.cell(child).blocks;
                if !blocks.is_empty() {
                    items.push(blocks);
                }
            }
        }
        if !items.is_empty() {
            self.add(Block::List { ordered, items }, flow);
        }
    }

    fn picture(&mut self, node: &Handle, style: &Style, flow: &mut Flow) {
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
            let words = format!(" {alt} ");
            flow.words(&words, &self.context.marks, self.context.align);
            return;
        };
        self.remote += usize::from(matches!(source, PictureSource::Remote(_)));
        let link = self.context.marks.link.clone();
        let picture = Picture {
            source,
            alt,
            width,
            height,
            link,
        };
        self.add(Block::Picture(picture), flow);
    }

    fn button(&mut self, node: &Handle, style: &Style, flow: &mut Flow) {
        let fill = frame_of(node, style).background;
        let mut inner = Flow::default();
        self.children(node, &mut inner);
        let label = plain_text(&inner.finish());
        let (Some(fill), Some(link), false) =
            (fill, self.context.marks.link.clone(), label.is_empty())
        else {
            self.children(node, flow);
            return;
        };
        let button = Button {
            label,
            link,
            fill,
            ink: self.context.marks.color,
            align: self.context.align,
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

/// Reads a whole mail, or `None` if it cannot be read safely.
pub(super) fn document(html: &str) -> Option<Document> {
    let tree = limits::tree(html)?;
    let mut walker = Walker {
        context: Context::default(),
        blocks_left: MAX_BLOCKS,
        text_left: MAX_TEXT,
        depth: 0,
        too_deep: false,
        remote: 0,
        complete: true,
    };
    let mut flow = Flow::default();
    walker.node(&tree.document, &mut flow);
    (!walker.too_deep).then(|| Document {
        blocks: flow.finish(),
        remote_pictures: walker.remote,
        complete: walker.complete,
    })
}
