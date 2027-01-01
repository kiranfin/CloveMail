//! HTML of a mail as a small model of blocks. Only what is on an allow list survives: text,
//! a few looks, tables, pictures and links to the web or to an address. Scripts, style sheets
//! and everything that could load something are left out.

mod columns;
mod css;
mod element;
mod export;
mod frame;
mod image;
mod inline;
mod limits;
mod links;
mod original;
mod pieces;
mod plain;
mod shade;
mod sheet;
mod sources;
mod style;
mod table;
mod text;
mod visit;
mod walk;

pub use text::readable;

#[cfg(test)]
mod styled_tests;
#[cfg(test)]
mod tests;

pub use columns::{Column, MAX_COLUMNS, Wanted, columns, total as columns_total};
pub use export::{simplified, to_html};
pub use frame::{Cell, Frame, Sides, Table, VAlign, Width};
pub use image::{Picture, PictureSource};
pub use original::original;
pub use plain::from_plain;
pub use shade::Shade;

use crate::AccentColor;

/// A mail ready to be drawn.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Document {
    /// Top to bottom.
    pub blocks: Vec<Block>,
    /// Pictures from the web, which stay blocked until a click.
    pub remote_pictures: usize,
    /// False when parts were left out, so that the original can be offered.
    pub complete: bool,
}

/// One piece of a mail that stands on its own lines.
#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    /// Running text.
    Text(Paragraph),
    /// A numbered or bulleted list.
    List {
        /// Whether the entries are numbered.
        ordered: bool,
        /// The blocks of each entry.
        items: Vec<Vec<Block>>,
    },
    /// Quoted text.
    Quote(Vec<Block>),
    /// Rows of cells, mostly used by mails to lay things out.
    Table(Table),
    /// Blocks that share a background, a width or a padding.
    Frame(Cell),
    /// A picture.
    Picture(Picture),
    /// A link that looks like a button.
    Button(Button),
    /// A line across.
    Rule,
}

/// Where lines stand.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Align {
    /// The usual.
    #[default]
    Left,
    /// In the middle.
    Center,
    /// At the right edge.
    Right,
}

/// A run of text with one alignment and size.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Paragraph {
    /// The text in pieces that look alike.
    pub spans: Vec<Span>,
    /// Where the lines stand.
    pub align: Align,
    /// 1 to 6 for a heading, 0 otherwise.
    pub heading: u8,
}

/// Text with one look.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Span {
    /// The words, already cleaned of marks that turn the writing around.
    pub text: String,
    /// How they look.
    pub marks: Marks,
}

/// The looks of text.
#[derive(Debug, Clone, Default, PartialEq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "four looks that are free of each other"
)]
pub struct Marks {
    /// Heavier letters.
    pub bold: bool,
    /// Slanted letters.
    pub italic: bool,
    /// A line below.
    pub underline: bool,
    /// A line through.
    pub strike: bool,
    /// Color of the letters.
    pub color: Option<AccentColor>,
    /// Height of the letters in pixels.
    pub size: Option<u8>,
    /// Where a click leads. Only `http`, `https` and `mailto`.
    pub link: Option<String>,
}

/// A link drawn as a button.
#[derive(Debug, Clone, PartialEq)]
pub struct Button {
    /// What it says.
    pub label: String,
    /// Where it leads.
    pub link: String,
    /// Its color.
    pub fill: AccentColor,
    /// The color of the words, if the mail says one.
    pub ink: Option<AccentColor>,
    /// Where it stands.
    pub align: Align,
}

/// What is drawn of a mail: its HTML if it has any, else its plain text. Everything that
/// speaks of what stands on screen has to start from here.
#[must_use]
pub fn document(text: Option<&str>, html: Option<&str>) -> Document {
    match html.filter(|html| !html.trim().is_empty()) {
        Some(html) => parse(html),
        None => from_plain(text.unwrap_or_default()),
    }
}

/// Reads the HTML of a mail. Never fails: input that is too large, too slow or too deep to
/// read safely comes out as its bare text.
#[must_use]
pub fn parse(html: &str) -> Document {
    walk::document(html).unwrap_or_else(|| limits::bare_text(html))
}
