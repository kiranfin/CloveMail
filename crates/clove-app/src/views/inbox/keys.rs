//! Moving through the list with the keyboard.

use clove_core::mail::Action;
use gpui_kit::{Context, KeyDownEvent, Modifiers, ScrollStrategy, Window};

use super::Inbox;

/// How many rows a page key jumps.
const PAGE: usize = 10;

/// The row a key leads to from `at`, of `count` rows. `None` for any other key.
pub(crate) fn target(key: &str, at: Option<usize>, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    let at_or = |first: usize, step: fn(usize) -> usize| at.map_or(first, step);
    let row = match key {
        "up" => at_or(0, |at| at.saturating_sub(1)),
        "down" => at_or(0, |at| at + 1),
        "pageup" => at_or(0, |at| at.saturating_sub(PAGE)),
        "pagedown" => at_or(0, |at| at + PAGE),
        "home" => 0,
        "end" => last,
        _ => return None,
    };
    Some(row.min(last))
}

impl Inbox {
    /// The keys that do something with the selection as a whole. `false` for any other.
    fn on_selection_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let held = event.keystroke.modifiers;
        match event.keystroke.key.as_str() {
            "a" if held.control => self.select_all(cx),
            "z" if held.control => self.take_back_move(cx),
            "escape" if !self.selection.marked.is_empty() => self.clear_selection(cx),
            "escape" if self.search.is_some() => self.close_search(window, cx),
            _ => return false,
        }
        true
    }

    /// The keys that do something with the picked mails. `false` for any other.
    fn on_action_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        if event.keystroke.modifiers.modified() {
            return false;
        }
        match event.keystroke.key.as_str() {
            "e" => self.act(Action::Archive, cx),
            "delete" => self.act(Action::Trash, cx),
            "u" => self.toggle_seen(cx),
            "j" => self.toggle_spam(cx),
            _ => return false,
        }
        true
    }

    pub(super) fn on_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A key that is held must not sweep the list away.
        if !event.is_held
            && (self.on_action_key(event, cx) || self.on_selection_key(event, window, cx))
        {
            cx.stop_propagation();
            return;
        }
        let held = event.keystroke.modifiers;
        if held.control {
            return;
        }
        let listed = self.listed_keys();
        let cursor = self.selection.cursor;
        let at = listed.iter().position(|&key| Some(key) == cursor);
        let Some(row) = target(&event.keystroke.key, at, listed.len()) else {
            return;
        };
        if let Some(&key) = listed.get(row) {
            self.select(
                key,
                Modifiers {
                    shift: held.shift,
                    ..Modifiers::none()
                },
                cx,
            );
            self.scroll.scroll_to_item(row, ScrollStrategy::Nearest);
        }
        cx.stop_propagation();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_move_through_the_list_and_stop_at_its_ends() {
        assert_eq!(target("down", None, 30), Some(0));
        assert_eq!(target("down", Some(29), 30), Some(29));
        assert_eq!(target("up", Some(0), 30), Some(0));
        assert_eq!(target("pagedown", Some(25), 30), Some(29));
        assert_eq!(target("end", Some(3), 30), Some(29));
        assert_eq!(target("a", Some(3), 30), None);
        assert_eq!(target("down", None, 0), None);
    }
}
