//! What lies above the pages: closing the modals on the way elsewhere, and where the keyboard
//! goes when something closes.

use gpui_kit::{App, Context, FocusHandle, Focusable, Window};

use super::{Page, Shell};

/// Where the keyboard of an open view is.
fn keys_of<V: Focusable, S>(
    open: Option<&(gpui_kit::Entity<V>, S)>,
    cx: &App,
) -> Option<FocusHandle> {
    open.map(|(view, _)| view.read(cx).focus_handle(cx))
}

impl Shell {
    /// Shows `page` in place of a draft, with nothing of the settings or rules above it.
    pub(super) fn go_to(&mut self, page: Page) {
        self.close_modals();
        self.page = page;
        self.writing.leave();
    }

    pub(super) fn close_modals(&mut self) {
        self.options.open = false;
        self.close_rules();
    }

    /// Whether settings or rules hide the page, so that keys must not act on it.
    pub(super) fn covered(&self) -> bool {
        self.options.open || self.rules.page.is_some() || self.rules.editor.is_some()
    }

    /// Whether something above the modals waits for an answer, which keys must not pass by.
    pub(super) fn asked(&self) -> bool {
        self.busy()
            || self.rules.editor.is_some()
            || self.rules.copy.is_some()
            || self.folder_dialog.is_some()
            || self.day_dialog.is_some()
            || self.picker.is_some()
    }

    /// The keyboard of whatever lies on top, in the order it is drawn in.
    fn topmost(&self, cx: &App) -> Option<FocusHandle> {
        let question = self.quit.as_ref().map(|(_, focus)| focus.clone());
        question
            .or_else(|| self.sending.as_ref().map(|asked| asked.focus.clone()))
            .or_else(|| self.writing.asking.as_ref().map(|(_, focus)| focus.clone()))
            .or_else(|| {
                self.writing
                    .taking
                    .as_ref()
                    .map(|taking| taking.focus.clone())
            })
            .or_else(|| keys_of(self.day_dialog.as_ref(), cx))
            .or_else(|| keys_of(self.folder_dialog.as_ref(), cx))
            .or_else(|| keys_of(self.rules.copy.as_ref(), cx))
            .or_else(|| keys_of(self.rules.editor.as_ref(), cx))
            .or_else(|| keys_of(self.picker.as_ref(), cx))
            .or_else(|| keys_of(self.dialog.as_ref(), cx))
            .or_else(|| keys_of(self.rules.page.as_ref(), cx))
            .or_else(|| keys_of(self.options.view.as_ref().filter(|_| self.options.open), cx))
    }

    /// What had the keyboard is gone, such as a closed menu: it goes to what lies on top, so
    /// that shortcuts and Escape go on.
    pub(super) fn keep_keys(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let keys = self.topmost(cx).unwrap_or_else(|| self.focus.clone());
        keys.focus(window, cx);
    }

    /// After a dialog closed: the keyboard goes to the one below, else back to the page.
    pub(super) fn give_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.keep_keys(window, cx);
        if self.topmost(cx).is_some() {
            return;
        }
        if let Some(front) = self.writing.front {
            self.show_tab(front, window, cx);
        } else if self.page == Page::Start {
            self.focus_start(window, cx);
        } else if self.page == Page::Inbox {
            self.inbox
                .update(cx, |inbox, cx| inbox.take_keys(window, cx));
        } else if self.page == Page::Drafts {
            self.drafts
                .update(cx, |drafts, cx| drafts.take_keys(window, cx));
        }
    }
}
