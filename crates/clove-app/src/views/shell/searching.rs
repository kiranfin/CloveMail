//! Opening the search, and looking through the open mail, from anywhere in the window.

use gpui_kit::{Context, Window};

use super::{Page, Shell};

impl Shell {
    /// Shows the search, which covers every address.
    pub(super) fn open_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A dialog that asks for something keeps the keyboard.
        if self.asked() {
            return;
        }
        self.go_to(Page::Inbox);
        self.inbox
            .update(cx, |inbox, cx| inbox.open_search(window, cx));
        cx.notify();
    }

    pub(super) fn find_in_mail(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.page == Page::Inbox && !self.composing() && !self.covered() {
            self.inbox
                .update(cx, |inbox, cx| inbox.find_in_mail(window, cx));
        }
    }
}
