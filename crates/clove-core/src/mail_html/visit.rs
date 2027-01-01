//! Walking every block of a mail, however deep it stands.

use super::Block;

/// Calls `see` with each block, top to bottom, the containing one before what is in it.
pub(crate) fn each<'a>(blocks: &'a [Block], see: &mut impl FnMut(&'a Block)) {
    for block in blocks {
        see(block);
        match block {
            Block::List { items, .. } => items.iter().for_each(|item| each(item, see)),
            Block::Quote(blocks) => each(blocks, see),
            Block::Table(table) => {
                let cells = table.rows.iter().flatten();
                cells.for_each(|cell| each(&cell.blocks, see));
            }
            Block::Frame(cell) => each(&cell.blocks, see),
            Block::Text(_) | Block::Picture(_) | Block::Button(_) | Block::Rule => {}
        }
    }
}
