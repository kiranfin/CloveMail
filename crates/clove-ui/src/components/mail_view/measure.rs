//! How wide the parts of a mail want to be, measured with the fonts they are drawn in. Only
//! tables and boxes without a width ask, and each is measured once for a mail and a zoom.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use clove_core::mail_html::{
    Block, Button, Cell, Document, Paragraph, Picture, Table, Wanted, columns, columns_total,
};
use gpui_kit::{FontWeight, SharedString, TextRun, WindowTextSystem, font, px};

use super::{picture, text::HEADINGS};

/// The smallest and the wanted width of a part, in pixels.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Widths {
    pub(super) min: f32,
    pub(super) want: f32,
}

impl Widths {
    const fn fixed(width: f32) -> Self {
        Self {
            min: width,
            want: width,
        }
    }

    fn widest(self, other: Self) -> Self {
        Self {
            min: self.min.max(other.min),
            want: self.want.max(other.want),
        }
    }

    fn plus(self, room: f32) -> Self {
        Self {
            min: self.min + room,
            want: self.want + room,
        }
    }
}

/// Lines longer than this are wide enough whatever they say, so they are not measured.
const LONG_LINE: usize = 300;
const WIDE: f32 = 2000.;
/// Of a line only the words with the most letters are measured, one of them is the widest.
const WORDS: usize = 3;

/// What was measured of one mail at one zoom. It holds the mail, so that the places of its
/// parts stay theirs.
pub(super) struct Measured {
    mail: Rc<Document>,
    zoom: f32,
    parts: RefCell<HashMap<(usize, u16), Widths>>,
}

impl Measured {
    pub(super) fn new(mail: Rc<Document>, zoom: f32) -> Self {
        Self {
            mail,
            zoom,
            parts: RefCell::default(),
        }
    }

    pub(super) fn is_of(&self, mail: &Rc<Document>, zoom: f32) -> bool {
        Rc::ptr_eq(&self.mail, mail) && self.zoom.to_bits() == zoom.to_bits()
    }
}

/// Measures with the fonts of the window.
pub(super) struct Ruler {
    pub(super) system: Rc<WindowTextSystem>,
    pub(super) family: SharedString,
    pub(super) measured: Rc<Measured>,
}

impl Ruler {
    fn words(&self, words: &str, size: f32, bold: bool) -> f32 {
        if words.is_empty() {
            return 0.;
        }
        if words.len() > LONG_LINE {
            return WIDE;
        }
        let mut drawn = font(self.family.clone());
        if bold {
            drawn.weight = FontWeight::SEMIBOLD;
        }
        let run = TextRun {
            len: words.len(),
            font: drawn,
            ..TextRun::default()
        };
        let size = px(size * self.measured.zoom);
        let words = SharedString::from(words.to_owned());
        let line = self.system.shape_line(words, size, &[run], None);
        f32::from(line.width).ceil() + 1.
    }

    /// The longest word and the longest line of a text.
    pub(super) fn text(&self, text: &str, size: f32, bold: bool) -> Widths {
        let mut found = Widths::default();
        for line in text.split('\n') {
            let mut words: Vec<&str> = line.split(' ').collect();
            words.sort_unstable_by_key(|word| std::cmp::Reverse(word.chars().count()));
            let longest = words.into_iter().take(WORDS);
            let min = longest.map(|word| self.words(word, size, bold));
            let line = Widths {
                min: min.fold(0., f32::max),
                want: self.words(line, size, bold),
            };
            found = found.widest(line);
        }
        found
    }

    fn paragraph(&self, paragraph: &Paragraph) -> Widths {
        let asked = paragraph.spans.iter().filter_map(|s| s.marks.size).max();
        let heading = usize::from(paragraph.heading)
            .checked_sub(1)
            .and_then(|at| HEADINGS.get(at).copied());
        let size = asked.map(f32::from).or(heading).unwrap_or(14.);
        let bold = paragraph.heading > 0 || paragraph.spans.iter().any(|s| s.marks.bold);
        self.text(&paragraph.text(), size, bold)
    }

    fn picture(&self, picture: &Picture, room: f32) -> Widths {
        if let Some(small) = picture::small_box(picture) {
            return Widths::fixed(small.0);
        }
        let wide = f32::from(picture.width.unwrap_or(240)).min(room);
        // A blocked one can give way down to its longest word.
        let words = self.text(&picture.alt, 11., false).min + 10.;
        Widths {
            min: words.min(wide),
            want: wide,
        }
    }

    fn button(&self, button: &Button) -> Widths {
        // The room inside and the line around it.
        self.text(&button.label, 14., false).plus(42.)
    }

    /// The widest of blocks that stand one below the other.
    pub(super) fn blocks(&self, blocks: &[Block], room: f32) -> Widths {
        let mut found = Widths::default();
        let mut beside = Widths::default();
        for block in blocks {
            let widths = self.block(block, room);
            // Pictures that follow each other stand side by side.
            beside = match block {
                Block::Picture(_) => Widths {
                    min: beside.min.max(widths.min),
                    want: beside.want + widths.want + if beside.want > 0. { 8. } else { 0. },
                },
                _ => Widths::default(),
            };
            found = found.widest(widths).widest(beside);
        }
        found
    }

    fn block(&self, block: &Block, room: f32) -> Widths {
        match block {
            Block::Text(paragraph) => self.paragraph(paragraph),
            Block::List { items, .. } => items
                .iter()
                .map(|item| self.blocks(item, room))
                .fold(Widths::default(), Widths::widest)
                .plus(26.),
            Block::Quote(blocks) => self.blocks(blocks, room).plus(14.),
            Block::Table(table) => self.table(table, room),
            Block::Frame(cell) => self.framed(cell, room),
            Block::Picture(picture) => self.picture(picture, room),
            Block::Button(button) => self.button(button),
            Block::Rule => Widths::default(),
        }
    }

    /// A box that stands on its own, with its width as far as it names one in pixels.
    pub(super) fn framed(&self, cell: &Cell, room: f32) -> Widths {
        let mut found = self.cell(cell, room);
        if let Some(clove_core::mail_html::Width::Pixels(wide)) = cell.frame.width {
            found.want = f32::from(wide).max(found.min);
        }
        if let Some(most) = cell.frame.max_width {
            found.want = found.want.min(f32::from(most)).max(found.min);
        }
        found
    }

    /// What is in a cell with the room around it.
    pub(super) fn cell(&self, cell: &Cell, room: f32) -> Widths {
        let key = (std::ptr::from_ref(cell).addr(), room_key(room));
        if let Some(&found) = self.measured.parts.borrow().get(&key) {
            return found;
        }
        let edges = cell.frame.padding.across() + cell.frame.border.across();
        let found = self.blocks(&cell.blocks, room).plus(f32::from(edges));
        self.measured.parts.borrow_mut().insert(key, found);
        found
    }

    /// What the cells of a table ask of its columns, and how many columns those are.
    pub(super) fn wanted(&self, table: &Table, room: f32) -> (Vec<Wanted>, usize) {
        let mut wanted = Vec::new();
        let mut number = 0;
        for row in &table.rows {
            let mut at = 0;
            for cell in row {
                let widths = self.cell(cell, room);
                wanted.push(Wanted {
                    at,
                    span: cell.columns(),
                    min: widths.min,
                    want: widths.want,
                    wish: cell.frame.width,
                });
                at += cell.columns();
            }
            number = number.max(at);
        }
        (wanted, number)
    }

    fn table(&self, table: &Table, room: f32) -> Widths {
        let (wanted, number) = self.wanted(table, room);
        let spacing = f32::from(table.spacing);
        let stretched = table.frame.width.is_some();
        let found = columns(&wanted, number, room, spacing, stretched);
        let (min, want) = columns_total(&found, spacing);
        let edges = table.frame.padding.across() + table.frame.border.across();
        Widths { min, want }.plus(f32::from(edges))
    }
}

/// Rooms that differ by less than a pixel are the same.
fn room_key(room: f32) -> u16 {
    // Clamped to what the type holds.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let key = room.clamp(0., f32::from(u16::MAX)) as u16;
    key
}
