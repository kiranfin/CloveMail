//! The looks of the boxes of a mail, as far as they are drawn.

use super::{Align, Block};
use crate::AccentColor;

/// Blocks with the looks around them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cell {
    /// Looks of the area.
    pub frame: Frame,
    /// What is in it.
    pub blocks: Vec<Block>,
    /// How many columns of its table it takes. 0 counts as 1.
    pub span: u8,
}

impl Cell {
    /// How many columns of its table it takes.
    #[must_use]
    pub fn columns(&self) -> usize {
        usize::from(self.span.max(1))
    }
}

/// A table that lays out several cells side by side.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Table {
    /// Looks of the table as a whole.
    pub frame: Frame,
    /// Room between cells, in pixels.
    pub spacing: u8,
    /// Rows of cells.
    pub rows: Vec<Vec<Cell>>,
}

/// The looks of an area.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "a look that is free of the others"
)]
pub struct Frame {
    /// Fill behind it.
    pub background: Option<AccentColor>,
    /// Room inside, in pixels.
    pub padding: Sides,
    /// Room above, in pixels.
    pub above: u8,
    /// Room below, in pixels.
    pub below: u8,
    /// How wide it wants to be.
    pub width: Option<Width>,
    /// How wide it may be at most, in pixels.
    pub max_width: Option<u16>,
    /// Thickness of the lines around it.
    pub border: Sides,
    /// Their color.
    pub border_color: Option<AccentColor>,
    /// Rounding of the corners, in pixels.
    pub radius: u8,
    /// Where its content stands from top to bottom.
    pub valign: VAlign,
    /// Where the box itself stands, once it is narrower than the room.
    pub place: Align,
    /// As wide as what is in it, as a table without a width is.
    pub fit: bool,
}

impl Frame {
    /// Whether drawing it changes anything.
    #[must_use]
    pub fn is_plain(&self) -> bool {
        self.background.is_none()
            && self.width.is_none()
            && self.max_width.is_none()
            && self.padding == Sides::default()
            && self.border == Sides::default()
            && (self.above, self.below) == (0, 0)
    }
}

/// A number of pixels for each side of a box.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Sides {
    /// Above.
    pub top: u8,
    /// To the right.
    pub right: u8,
    /// Below.
    pub bottom: u8,
    /// To the left.
    pub left: u8,
}

impl Sides {
    /// The same on every side.
    #[must_use]
    pub const fn all(size: u8) -> Self {
        Self {
            top: size,
            right: size,
            bottom: size,
            left: size,
        }
    }

    /// Left and right together.
    #[must_use]
    pub fn across(self) -> u16 {
        u16::from(self.left) + u16::from(self.right)
    }
}

/// A wish for a width.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Width {
    /// So many pixels.
    Pixels(u16),
    /// So much of the room around it.
    Percent(u8),
}

/// Where the content of a cell stands from top to bottom.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum VAlign {
    /// At the upper edge.
    Top,
    /// In the middle, as browsers do in tables.
    #[default]
    Middle,
    /// At the lower edge.
    Bottom,
}
