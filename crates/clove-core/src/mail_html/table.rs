//! Tables. Mails lay themselves out with them, so most of them only wrap something and are
//! taken apart again.

use markup5ever_rcdom::{Handle, NodeData};

use super::{Block, Cell, element::background, walk::Walker};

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

/// Text that stands in a table outside of its cells, such as a caption.
fn outside_cells(node: &Handle) -> impl Iterator<Item = Handle> {
    let children = node.children.borrow().clone();
    children.into_iter().filter(
        |child| matches!(&child.data, NodeData::Element { name, .. } if &*name.local == "caption"),
    )
}

impl Walker {
    /// The blocks a table stands for.
    pub(super) fn table(&mut self, node: &Handle) -> Vec<Block> {
        let mut blocks: Vec<Block> = outside_cells(node)
            .flat_map(|caption| self.cell(&caption).blocks)
            .collect();
        let mut found = Vec::new();
        rows(node, &mut found);
        let table: Vec<Vec<Cell>> = found.iter().filter_map(|row| self.row(row)).collect();
        blocks.extend(unwrapped(table));
        blocks
    }

    /// The cells of a row that hold something or take room.
    fn row(&mut self, row: &Handle) -> Option<Vec<Cell>> {
        if self.is_full() {
            return None;
        }
        let background = background(row);
        let children = row.children.borrow().clone();
        let mut cells = Vec::new();
        for child in &children {
            if self.is_full() {
                break;
            }
            if matches!(&child.data, NodeData::Element { name, .. }
                if matches!(&*name.local, "td" | "th"))
            {
                let mut cell = self.cell(child);
                cell.frame.background = cell.frame.background.or(background);
                cells.push(cell);
            }
        }
        let used = cells.iter().any(|cell| !cell.blocks.is_empty());
        used.then_some(cells)
    }
}

/// Rows of a single cell need no table: they are just areas one below the other.
fn unwrapped(table: Vec<Vec<Cell>>) -> Vec<Block> {
    if table.iter().any(|row| row.len() > 1) {
        return vec![Block::Table(table)];
    }
    let cells = table.into_iter().flatten();
    cells.flat_map(framed).collect()
}

/// A frame only where it changes something.
pub(super) fn framed(cell: Cell) -> Vec<Block> {
    if cell.frame.is_plain() || cell.blocks.is_empty() {
        cell.blocks
    } else {
        vec![Block::Frame(cell)]
    }
}
