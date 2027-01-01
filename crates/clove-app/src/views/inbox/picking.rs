//! Picking mails with the mouse alone: the button above the list that gives every row a box,
//! and the box over all of them.

use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, Window, div, px,
};

use super::Inbox;
use crate::{
    components::{CheckRow, TextButton, Tick},
    strings,
};

impl Inbox {
    /// Gives the rows their boxes, or takes them away again.
    pub(super) fn set_picking(
        &mut self,
        picking: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The keys go on in the list.
        self.focus.focus(window, cx);
        self.selection.set_picking(picking);
        self.open_picked(cx);
        cx.notify();
    }

    /// What follows the title of the list: `place`, and at the end the button for the boxes
    /// where there is something to pick or boxes to take away.
    pub(super) fn tools(&self, place: AnyElement, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let picking = self.selection.picking;
        if !picking && self.listed.is_empty() {
            return vec![place];
        }
        let (text, tip) = if picking {
            (strings::PICKING_DONE, strings::PICKING_DONE_TIP)
        } else {
            (strings::PICKING, strings::PICKING_TIP)
        };
        let switch = cx.listener(move |this: &mut Self, _, window, cx| {
            this.set_picking(!picking, window, cx);
        });
        // An id of its own for each, so that no tooltip of the other one stays.
        let id = if picking { "picking-done" } else { "picking" };
        let button = TextButton::new(id, text, tip, switch);
        let space = div().flex_1();
        vec![place, space.into_any_element(), button.into_any_element()]
    }

    /// Above the rows with boxes, the one that ticks or clears all of them, and beside it
    /// how many are ticked.
    pub(super) fn all_box(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.selection.picking || self.listed.is_empty() {
            return None;
        }
        let count = self.selection.marked.len();
        let tick = Tick::over(count, self.listed.len());
        let all = tick == Tick::On;
        let click = cx.listener(move |this: &mut Self, _, window, cx| {
            this.focus.focus(window, cx);
            if all {
                this.clear_selection(cx);
            } else {
                this.select_all(cx);
            }
        });
        let line = CheckRow::new("pick-all", strings::PICK_ALL, all, click)
            .tick(tick)
            .inline();
        let line = if count == 0 {
            line
        } else {
            line.side(format!("{count} {}", strings::PICKED))
        };
        let row = div().flex_shrink_0().flex().pb(px(4.));
        Some(row.child(line).into_any_element())
    }
}
