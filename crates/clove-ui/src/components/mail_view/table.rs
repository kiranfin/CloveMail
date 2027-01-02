//! Tables. Every row gets the same column widths, so that their cells line up.

use clove_core::mail_html::{
    Cell, Column, MAX_COLUMNS, Sides, Table, VAlign, columns, columns_total,
};
use gpui_kit::{
    AnyElement, Div, ElementId, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _, div,
    prelude::FluentBuilder as _, px,
};

use super::Painter;

/// Rows of at most so many columns are filled up with empty places where they have fewer
/// cells.
const FILLED: usize = 16;

/// The cells of so many rows can be found by tests. Naming all of a huge table would cost.
const NAMED_ROWS: usize = 100;

/// A table with lines holds data, whose cells have to stay side by side. One without lays a
/// mail out, and its cells may go one below the other.
fn lays_out(table: &Table) -> bool {
    let mut cells = table.rows.iter().flatten();
    table.frame.border == Sides::default() && cells.all(|c| c.frame.border == Sides::default())
}

/// The part of a row that so many of its columns may claim.
fn fair(spanned: usize, columns: usize, room: f32) -> f32 {
    let part = |number: usize| f32::from(u16::try_from(number).unwrap_or(u16::MAX));
    room * part(spanned) / part(columns.max(1))
}

/// The flex values of one column, or of several that a cell spans. A cell that may `stack`
/// keeps its smallest width. Others keep it up to their share of the row, so that a long
/// word gives way and not the short ones beside it.
fn sized(element: Div, column: Column, (room, share): (f32, Option<f32>)) -> Div {
    // A word wider than the whole window has to break after all.
    let min = column.min.min(room);
    let floor = share.map_or(min, |share| min.min(share));
    let mut element = element.flex_basis(px(min)).min_w(px(floor)).flex_shrink_1();
    element.style().flex_grow = Some(column.grow);
    element.when_some(column.max, |this, max| this.max_w(px(max.max(min))))
}

/// A box of its own in which a wide table moves, so that the mail never does.
fn sideways(table: usize, wide: Div) -> AnyElement {
    let mut moved = div()
        .id(("mail-wide", table))
        .test_support()
        .w_full()
        .overflow_x_scroll()
        .child(wide.flex_shrink_0());
    moved.style().restrict_scroll_to_axis = Some(true);
    moved.into_any_element()
}

impl Painter {
    pub(super) fn table(&mut self, table: &Table) -> AnyElement {
        let frame = table.frame;
        let outer = self.across;
        let spacing = f32::from(table.spacing);
        let edges = f32::from(frame.padding.across() + frame.border.across());
        let room = self.limit(&frame).unwrap_or(outer).min(outer);
        let room = (room - edges).max(0.);
        let (wanted, number) = self.ruler.wanted(table, room);
        let mut room = room;
        let mut found = columns(&wanted, number, room, spacing, frame.width.is_some());
        let stack = lays_out(table);
        // A finger moves a table of data sideways instead of squeezing its words.
        let narrowest = columns_total(&found, spacing).0;
        let scrolls = self.touch.is_some() && !stack && narrowest > room;
        if scrolls {
            room = narrowest;
            found = columns(&wanted, number, room, spacing, frame.width.is_some());
        }
        let widest = columns_total(&found, spacing).1 + edges;
        let at = self.tables;
        self.tables += 1;
        self.across = room;
        let drawn = self.dressed(&frame, |painter| {
            let rows = table.rows.iter().enumerate();
            let rows: Vec<Div> = rows
                .map(|(row, cells)| painter.row((at, row), cells, &found, (spacing, stack)))
                .collect();
            div().flex().flex_col().gap(px(spacing)).children(rows)
        });
        self.across = outer;
        if scrolls {
            return sideways(at, drawn.w(px(room + edges)));
        }
        self.placed(drawn, &frame, Some(widest)).into_any_element()
    }

    /// One row of a table.
    fn row(
        &mut self,
        (table, row): (usize, usize),
        cells: &[Cell],
        columns: &[Column],
        (spacing, stack): (f32, bool),
    ) -> Div {
        let line = div().w_full().flex().gap(px(spacing));
        let mut line = line.when(stack, Div::flex_wrap);
        let mut at = 0;
        for (number, cell) in cells.iter().enumerate() {
            let end = (at + cell.columns()).min(columns.len());
            let spanned = columns.get(at..end).unwrap_or_default();
            let column = Column::spanning(spanned, spacing);
            let name = format!("mail-cell-{table}-{row}-{number}");
            let drawn = self.cell(cell);
            let share = (!stack).then(|| fair(spanned.len(), columns.len(), self.across));
            let place = sized(drawn, column, (self.across, share));
            line = if row < NAMED_ROWS {
                line.child(place.id(ElementId::Name(name.into())).test_support())
            } else {
                line.child(place)
            };
            at += cell.columns();
        }
        if columns.len() <= FILLED.min(MAX_COLUMNS) {
            for column in columns.iter().skip(at) {
                let share = (!stack).then(|| fair(1, columns.len(), self.across));
                line = line.child(sized(div(), *column, (self.across, share)));
            }
        }
        line
    }

    /// A cell with its content at the top, in the middle or at the bottom.
    fn cell(&mut self, cell: &Cell) -> Div {
        let outer = self.across;
        let frame = cell.frame;
        let edges = f32::from(frame.padding.across() + frame.border.across());
        self.across = (outer - edges).max(0.);
        let drawn = self.dressed(&frame, |painter| {
            let content = painter.column(&cell.blocks);
            div().flex().flex_col().child(content)
        });
        self.across = outer;
        match frame.valign {
            VAlign::Top => drawn.justify_start(),
            VAlign::Middle => drawn.justify_center(),
            VAlign::Bottom => drawn.justify_end(),
        }
    }
}
