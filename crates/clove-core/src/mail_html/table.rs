//! Tables. Mails lay themselves out with them, so most of them only wrap something and are
//! taken apart again.

use markup5ever_rcdom::{Handle, NodeData};

use crate::AccentColor;

use super::{
    Align, Block, Cell, Frame, Sides, Table,
    element::{Around, attribute, frame_of, valign},
    style::{self, Style},
    walk::Walker,
};

/// Most columns one cell may take.
const MAX_SPAN: u8 = 20;

/// What a browser puts between cells when a table says nothing. The one pixel it puts inside
/// them is left out, it would only keep wrapping tables from being taken apart.
const SPACING: u8 = 2;

/// The lines the old `border` attribute asks for.
const LINE: AccentColor = AccentColor::new(0xa0, 0xa0, 0xa0);

/// A row of at most this height with a fill and nothing in it is a line across.
const THIN: u16 = 4;

/// The rows below a table, looking through `tbody` and its like but not into other tables.
fn rows(node: &Handle, found: &mut Vec<Handle>) {
    for child in node.children.borrow().iter() {
        let NodeData::Element { name, .. } = &child.data else {
            continue;
        };
        match &*name.local {
            "tr" => found.push(child.clone()),
            "tbody" | "thead" | "tfoot" | "center" | "form" => rows(child, found),
            _ => {}
        }
    }
}

fn is(node: &Handle, names: &[&str]) -> bool {
    matches!(&node.data, NodeData::Element { name, .. } if names.contains(&&*name.local))
}

/// An attribute of a table that counts pixels, or else `usual`.
fn attribute_room(node: &Handle, name: &str, usual: u8) -> u8 {
    let written = attribute(node, name).and_then(|v| style::room(&v));
    written.unwrap_or(usual)
}

fn spacing(node: &Handle, style: &Style) -> u8 {
    if style.get("border-collapse") == Some("collapse") {
        return 0;
    }
    attribute_room(node, "cellspacing", SPACING).min(16)
}

/// What the cells of a table and of a row take over.
#[derive(Clone, Copy)]
struct Taken {
    around: Around,
    background: Option<AccentColor>,
}

impl Walker {
    /// The blocks a table stands for, with its looks around them.
    pub(super) fn table(&mut self, node: &Handle, style: &Style) -> Vec<Block> {
        let mut frame = self.frame(node, style);
        frame.fit = frame.width.is_none();
        let aligned = attribute(node, "align").and_then(|a| style::align(&a));
        frame.place = aligned.unwrap_or(frame.place);
        let mut blocks: Vec<Block> = self.captions(node);
        let mut table = self.rows(node, style);
        if attribute_room(node, "border", 0) > 0 {
            lined(&mut frame);
            table.iter_mut().flatten().for_each(|c| lined(&mut c.frame));
        }
        if table.iter().any(|row| row.len() > 1) {
            let spacing = spacing(node, style);
            blocks.push(Block::Table(Table {
                frame,
                spacing,
                rows: table,
            }));
            return blocks;
        }
        blocks.extend(unwrapped(table, &frame));
        framed(Cell {
            frame,
            blocks,
            span: 1,
        })
    }

    /// Text that stands in a table outside of its cells.
    fn captions(&mut self, node: &Handle) -> Vec<Block> {
        let children = node.children.borrow().clone();
        let captions = children.iter().filter(|c| is(c, &["caption"]));
        captions.flat_map(|c| self.cell(c).blocks).collect()
    }

    fn rows(&mut self, node: &Handle, style: &Style) -> Vec<Vec<Cell>> {
        let around = Around {
            padding: attribute_room(node, "cellpadding", 0),
            valign: valign(node, style).unwrap_or_default(),
            place: Align::Left,
        };
        let mut found = Vec::new();
        rows(node, &mut found);
        let taken = Taken {
            around,
            background: None,
        };
        found
            .iter()
            .filter_map(|row| self.row(row, taken))
            .collect()
    }

    /// The cells of a row that hold something or take room.
    fn row(&mut self, row: &Handle, mut taken: Taken) -> Option<Vec<Cell>> {
        if self.is_full() {
            return None;
        }
        let sheet = self.sheet();
        let written = attribute(row, "style").unwrap_or_default();
        let style = sheet.style_of(row, &written);
        if style.hides() {
            return None;
        }
        taken.background = frame_of(row, &style, taken.around).background;
        taken.around.valign = valign(row, &style).unwrap_or(taken.around.valign);
        let children = row.children.borrow().clone();
        let mut cells = Vec::new();
        for child in children.iter().filter(|c| is(c, &["td", "th"])) {
            if self.is_full() {
                break;
            }
            if let Some(mut cell) = self.shown_cell(child, taken.around) {
                cell.frame.background = cell.frame.background.or(taken.background);
                cells.push(cell);
            }
        }
        let used = cells.iter().any(|cell| !cell.blocks.is_empty());
        if used {
            return Some(cells);
        }
        line_across(&children, &cells)
    }

    /// A cell of a row, unless it is hidden.
    fn shown_cell(&mut self, node: &Handle, around: Around) -> Option<Cell> {
        let mut cell = self.cell_in(node, around)?;
        let span = attribute(node, "colspan").and_then(|s| s.trim().parse::<u8>().ok());
        cell.span = span.unwrap_or(1).clamp(1, MAX_SPAN);
        Some(cell)
    }
}

/// Gives a box the usual line, unless it says its own.
fn lined(frame: &mut Frame) {
    if frame.border == Sides::default() {
        frame.border = Sides::all(1);
        frame.border_color = Some(LINE);
    }
}

/// An empty row as the line it draws, if it is a thin one with a fill.
fn line_across(children: &[Handle], cells: &[Cell]) -> Option<Vec<Cell>> {
    let thin = children.iter().any(|child| {
        let height = attribute(child, "height").and_then(|h| style::pixels(&h));
        height.is_some_and(|h| (1..=THIN).contains(&h))
    });
    let filled = cells.iter().any(|cell| cell.frame.background.is_some());
    let columns: usize = cells.iter().map(Cell::columns).sum();
    (thin && filled).then(|| {
        vec![Cell {
            frame: Frame::default(),
            blocks: vec![Block::Rule],
            span: u8::try_from(columns).unwrap_or(MAX_SPAN),
        }]
    })
}

/// Rows of a single cell need no table: they are just areas one below the other. Those of a
/// table without a width are as wide as their content and stand where the table would.
fn unwrapped(table: Vec<Vec<Cell>>, around: &Frame) -> Vec<Block> {
    let cells = table.into_iter().flatten();
    cells
        .flat_map(|mut cell| {
            if around.fit && cell.frame.width.is_none() {
                cell.frame.fit = true;
                cell.frame.place = around.place;
            }
            framed(cell)
        })
        .collect()
}

/// A frame only where it changes something.
pub(super) fn framed(cell: Cell) -> Vec<Block> {
    if cell.frame.is_plain() || cell.blocks.is_empty() {
        cell.blocks
    } else {
        vec![Block::Frame(cell)]
    }
}
