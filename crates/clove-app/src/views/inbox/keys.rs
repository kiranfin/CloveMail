//! Moving through the list with the keyboard.

use clove_core::mail::Action;
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, KeyDownEvent, Modifiers,
    ParentElement as _, ScrollStrategy, Styled as _, Window, div, point,
    prelude::FluentBuilder as _, px,
};

use super::Inbox;
use crate::{
    components::MAIL_ROW,
    shortcuts::{self, Does, Place},
    theme,
};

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
    /// Does what a key of the table stands for. `false` for any other.
    fn on_table_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match shortcuts::pressed(Place::List, &event.keystroke) {
            Some(Does::Archive) => self.act(Action::Archive, cx),
            Some(Does::Trash) => self.act(Action::Trash, cx),
            Some(Does::ToggleSeen) => self.toggle_seen(cx),
            Some(Does::ToggleSpam) => self.toggle_spam(cx),
            Some(Does::SelectAll) => self.select_all(cx),
            Some(Does::Menu) => self.open_menu_at_cursor(window, cx),
            _ => return false,
        }
        true
    }

    /// Space ticks the box of the row the keys are on, while there are boxes.
    fn on_space(&mut self, cx: &mut Context<Self>) -> bool {
        let at = self.selection.place().filter(|_| self.selection.picking);
        if let Some(key) = at {
            self.toggle_box(key, cx);
        }
        at.is_some()
    }

    /// Escape takes the boxes away, else it lets go of the selection, then closes the search, then the open mail.
    fn on_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.selection.picking {
            self.set_picking(false, window, cx);
        } else if !self.selection.marked.is_empty() {
            self.clear_selection(cx);
        } else if self.search.is_some() {
            self.close_search(window, cx);
        } else if self.selection.cursor.is_some() {
            self.close_picked(cx);
        } else {
            return false;
        }
        true
    }

    /// The menu of the row the keys are on, beside that row.
    fn open_menu_at_cursor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let listed = self.listed_keys();
        let cursor = self.selection.place();
        let Some(row) = listed.iter().position(|&key| Some(key) == cursor) else {
            return;
        };
        let scroll = self.scroll.0.borrow().base_handle.clone();
        let (list, moved) = (scroll.bounds(), scroll.offset().y);
        let rows_above = f32::from(u16::try_from(row).unwrap_or(u16::MAX));
        let below = px(MAIL_ROW * (rows_above + 0.5)) + moved;
        let at = point(
            list.left() + px(40.),
            (list.top() + below).max(list.top()).min(list.bottom()),
        );
        self.open_menu(listed[row], at, window, cx);
    }

    pub(super) fn on_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A key that is held must not sweep the list away.
        let done = !event.is_held
            && (self.on_table_key(event, window, cx)
                || (event.keystroke.key == "escape" && self.on_escape(window, cx))
                || (event.keystroke.key == "space" && self.on_space(cx)));
        if done {
            cx.stop_propagation();
            return;
        }
        let held = event.keystroke.modifiers;
        if held.control {
            return;
        }
        let listed = self.listed_keys();
        let cursor = self.selection.place();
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

impl Inbox {
    /// The body of the panel as what takes the keyboard, also while nothing is listed. A
    /// ring shows that it does where no row can.
    pub(super) fn keyboard(
        &self,
        body: AnyElement,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let empty = self.listed.is_empty();
        let ring = if self.focus.is_focused(window) {
            theme::current(cx).colors.accent.into()
        } else {
            gpui_kit::transparent_black()
        };
        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .size_full()
            .flex()
            .flex_col()
            .when(empty, |this| this.border_1().border_color(ring))
            .child(body)
            .into_any_element()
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
