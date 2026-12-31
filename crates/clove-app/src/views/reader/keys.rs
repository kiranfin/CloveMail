//! The open mail with the keyboard: it takes it with F6 and scrolls.

use gpui_kit::{App, Context, KeyDownEvent, Window};

use super::Reader;
use crate::{
    components::scroll_by_key,
    shortcuts::{self, Does, Place},
};

impl Reader {
    /// Whether the keyboard is on the mail or on something in it.
    pub(crate) fn has_keys(&self, window: &Window, cx: &App) -> bool {
        self.focus.contains_focused(window, cx)
    }

    /// Puts the keyboard on the mail. `false` while none is on screen.
    pub(crate) fn take_keys(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let open = matches!(self.state, super::State::Ready(_));
        if open {
            self.focus.focus(window, cx);
            cx.notify();
        }
        open
    }

    pub(super) fn on_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let scrolls = shortcuts::pressed(Place::Reader, &event.keystroke) == Some(Does::Step);
        // A field or a button of the mail that has the keyboard keeps its keys.
        if scrolls
            && self.focus.is_focused(window)
            && scroll_by_key(&self.scroll, &event.keystroke.key)
        {
            cx.stop_propagation();
            cx.notify();
        }
    }
}
