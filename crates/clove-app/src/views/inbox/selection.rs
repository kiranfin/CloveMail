//! Which mails are picked: one, several with Shift and Ctrl, or by their boxes.

use std::collections::HashSet;

use clove_core::mail::{AccountId, MessageKey};
use gpui_kit::{ClickEvent, Context, Modifiers, ScrollStrategy};

use super::{Inbox, Load, Place};

/// The picked mails of the list.
#[derive(Default)]
pub(super) struct Selection {
    /// The one the keys are on, and the only one while no more are picked.
    pub(super) cursor: Option<MessageKey>,
    /// Whether the rows have boxes to tick. Then the cursor alone picks nothing.
    pub(super) picking: bool,
    /// All picked ones while there are two or more, else empty. With boxes, all ticked ones.
    pub(super) marked: HashSet<MessageKey>,
    /// Where a range starts.
    anchor: Option<MessageKey>,
    /// The one that was closed again, so that the keys go on from it.
    closed: Option<MessageKey>,
}

impl Selection {
    pub(super) fn contains(&self, key: MessageKey) -> bool {
        if self.marked.is_empty() && !self.picking {
            self.cursor == Some(key)
        } else {
            self.marked.contains(&key)
        }
    }

    /// Picks only this one.
    pub(super) fn only(&mut self, key: Option<MessageKey>) {
        self.cursor = key;
        self.anchor = key;
        self.closed = None;
        self.marked.clear();
    }

    /// Puts the keys on this one. With boxes that ticks nothing and keeps what is ticked.
    pub(super) fn move_to(&mut self, key: Option<MessageKey>) {
        if self.picking {
            self.cursor = key;
            self.anchor = key;
            self.closed = None;
        } else {
            self.only(key);
        }
    }

    /// Gives the rows their boxes, or takes them away again. What several were picked with
    /// Shift or Ctrl stays ticked.
    pub(super) fn set_picking(&mut self, picking: bool) {
        if !picking || self.marked.is_empty() {
            self.close();
        }
        self.picking = picking;
    }

    /// Whether this one is picked and no other.
    fn is_only(&self, key: MessageKey) -> bool {
        self.marked.is_empty() && self.cursor == Some(key)
    }

    /// Lets go of the picked mail and remembers its place.
    fn close(&mut self) {
        let at = self.cursor;
        self.only(None);
        self.anchor = at;
        self.closed = at;
    }

    /// The mail the keys stand on, also after it was closed.
    pub(super) fn place(&self) -> Option<MessageKey> {
        self.cursor.or(self.closed)
    }

    /// Picks everything from the anchor to `to`, in the order of `listed`.
    fn range(&mut self, to: MessageKey, listed: &[MessageKey]) {
        let place = |key| listed.iter().position(|&one| Some(one) == key);
        let (Some(end), start) = (place(Some(to)), place(self.anchor)) else {
            return;
        };
        let start = start.unwrap_or(end);
        // A range adds to the ticked boxes, and replaces what was picked without them.
        if !self.picking {
            self.marked.clear();
        }
        let range = &listed[start.min(end)..=start.max(end)];
        self.marked.extend(range.iter().copied());
        self.anchor = listed.get(start).copied();
        self.cursor = Some(to);
        self.settle();
    }

    /// Adds `key` or takes it out again.
    pub(super) fn toggle(&mut self, key: MessageKey) {
        if self.marked.is_empty() && !self.picking {
            self.marked.extend(self.cursor);
        }
        if self.marked.remove(&key) {
            // With boxes the keys stay where the box was cleared.
            self.cursor = if self.picking {
                Some(key)
            } else {
                self.marked.iter().copied().max()
            };
        } else {
            self.marked.insert(key);
            self.cursor = Some(key);
        }
        self.anchor = self.cursor;
        self.settle();
    }

    /// One picked mail is no selection, unless its box is ticked.
    fn settle(&mut self) {
        if !self.picking && self.marked.len() < 2 {
            if let Some(&one) = self.marked.iter().next() {
                self.cursor = Some(one);
            }
            self.marked.clear();
        }
    }

    /// Lets go of what is not listed any more.
    pub(super) fn keep(&mut self, listed: &[MessageKey]) {
        let there: HashSet<MessageKey> = listed.iter().copied().collect();
        self.marked.retain(|key| there.contains(key));
        self.closed = self.closed.filter(|key| there.contains(key));
        if self.cursor.is_some_and(|key| !there.contains(&key)) {
            self.cursor = self.marked.iter().copied().max();
        }
        self.settle();
    }
}

impl Inbox {
    pub(super) fn listed_keys(&self) -> Vec<MessageKey> {
        let Load::Ready(mails) = &self.load else {
            return Vec::new();
        };
        self.listed.iter().map(|&i| mails[i].key).collect()
    }

    /// Picks by a click or a key: Shift picks a range, Ctrl one more or one less.
    pub(super) fn select(&mut self, key: MessageKey, held: Modifiers, cx: &mut Context<Self>) {
        if held.shift {
            let listed = self.listed_keys();
            self.selection.range(key, &listed);
        } else if self.selection.picking {
            self.selection.move_to(Some(key));
        } else if held.control {
            self.selection.toggle(key);
        } else {
            self.selection.only(Some(key));
        }
        self.open_picked(cx);
        cx.notify();
    }

    /// A click on a row. With boxes it ticks or clears one. One on the open mail closes it again, unless it is the second
    /// half of a double click.
    pub(super) fn click_row(
        &mut self,
        key: MessageKey,
        click: &ClickEvent,
        cx: &mut Context<Self>,
    ) {
        let held = click.modifiers();
        if self.selection.picking && !held.shift {
            self.toggle_box(key, cx);
        } else if held.shift || held.control || !self.selection.is_only(key) {
            self.select(key, held, cx);
        } else if click.click_count() < 2 {
            self.close_picked(cx);
        }
    }

    /// Ticks the box of a row, or clears it.
    pub(super) fn toggle_box(&mut self, key: MessageKey, cx: &mut Context<Self>) {
        self.selection.toggle(key);
        self.open_picked(cx);
        cx.notify();
    }

    /// Closes the open mail.
    pub(super) fn close_picked(&mut self, cx: &mut Context<Self>) {
        self.selection.close();
        self.open_picked(cx);
        cx.notify();
    }

    pub(super) fn select_all(&mut self, cx: &mut Context<Self>) {
        let listed = self.listed_keys();
        if let (Some(&first), Some(&last)) = (listed.first(), listed.last()) {
            self.selection.only(Some(first));
            self.selection.range(last, &listed);
            self.open_picked(cx);
            cx.notify();
        }
    }

    /// Keeps only the mail the keys are on.
    pub(super) fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.selection.only(self.selection.cursor);
        self.open_picked(cx);
        cx.notify();
    }

    /// The picked mails in the order of the list.
    pub(crate) fn picked_keys(&self) -> Vec<MessageKey> {
        let Load::Ready(mails) = &self.load else {
            return Vec::new();
        };
        let listed = self.listed.iter().map(|&i| mails[i].key);
        listed.filter(|&key| self.selection.contains(key)).collect()
    }

    /// The one address all of these mails came to, if it is one.
    pub(crate) fn account_of(&self, keys: &[MessageKey]) -> Option<AccountId> {
        let mut mails = self.mails_of(keys);
        let first = mails.next()?.account;
        mails.all(|mail| mail.account == first).then_some(first)
    }
}

impl Inbox {
    /// Lists the inboxes with this mail picked, which opens it.
    pub(crate) fn reveal(&mut self, key: MessageKey, cx: &mut Context<Self>) {
        self.sought = Some(key);
        self.show(Place::All, cx);
        // It may have just arrived.
        self.restart(cx);
        self.narrow(cx);
        cx.notify();
    }

    /// Picks a mail of the place that is shown, once it is listed.
    pub(crate) fn seek(&mut self, key: MessageKey, cx: &mut Context<Self>) {
        self.sought = Some(key);
        self.pick_sought();
        self.narrow(cx);
        cx.notify();
    }

    /// Picks the mail that is looked for once it is listed.
    pub(super) fn pick_sought(&mut self) {
        let Some(key) = self.sought else {
            return;
        };
        let listed = self.listed_keys();
        if let Some(row) = listed.iter().position(|&one| one == key) {
            self.sought = None;
            self.selection = Selection::default();
            self.selection.only(Some(key));
            self.scroll.scroll_to_item(row, ScrollStrategy::Center);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(numbers: &[i64]) -> Vec<MessageKey> {
        numbers.iter().map(|&n| MessageKey(n)).collect()
    }

    fn marked(selection: &Selection) -> Vec<i64> {
        let mut marked: Vec<i64> = selection.marked.iter().map(|key| key.0).collect();
        marked.sort_unstable();
        marked
    }

    #[test]
    fn shift_picks_from_the_start_of_the_range_and_ctrl_single_ones() {
        let listed = keys(&[1, 2, 3, 4, 5]);
        let mut selection = Selection::default();
        selection.only(Some(MessageKey(3)));

        selection.range(MessageKey(5), &listed);
        assert_eq!(marked(&selection), [3, 4, 5]);
        selection.range(MessageKey(2), &listed);
        assert_eq!(marked(&selection), [2, 3]);

        selection.toggle(MessageKey(5));
        assert_eq!(marked(&selection), [2, 3, 5]);
        selection.toggle(MessageKey(5));
        selection.toggle(MessageKey(2));
        assert_eq!(marked(&selection), [] as [i64; 0]);
        assert_eq!(selection.cursor, Some(MessageKey(3)));
    }

    #[test]
    fn a_closed_mail_keeps_its_place_until_it_is_gone() {
        let mut selection = Selection::default();
        selection.only(Some(MessageKey(2)));

        selection.close();
        assert_eq!(
            (selection.cursor, selection.place()),
            (None, Some(MessageKey(2)))
        );

        selection.keep(&keys(&[1, 3]));
        assert_eq!(selection.place(), None);
    }

    #[test]
    fn a_ticked_box_counts_alone_and_the_keys_tick_nothing() {
        let listed = keys(&[1, 2, 3, 4]);
        let mut selection = Selection::default();
        selection.only(Some(MessageKey(1)));
        selection.set_picking(true);
        assert!(!selection.contains(MessageKey(1)));

        selection.toggle(MessageKey(2));
        selection.move_to(Some(MessageKey(4)));
        assert_eq!(marked(&selection), [2]);
        assert!(!selection.contains(MessageKey(4)));

        selection.range(MessageKey(3), &listed);
        assert_eq!(marked(&selection), [2, 3, 4]);

        selection.set_picking(false);
        assert_eq!(marked(&selection), [] as [i64; 0]);
        assert_eq!(selection.cursor, None);
    }

    #[test]
    fn what_is_not_listed_any_more_is_let_go() {
        let mut selection = Selection::default();
        selection.only(Some(MessageKey(1)));
        selection.range(MessageKey(3), &keys(&[1, 2, 3]));

        selection.keep(&keys(&[2]));

        assert_eq!(
            (selection.cursor, marked(&selection)),
            (Some(MessageKey(2)), vec![])
        );
    }
}
