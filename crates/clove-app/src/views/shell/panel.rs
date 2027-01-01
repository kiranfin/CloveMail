//! What the side panel is told of the window.

use gpui_kit::{AnyElement, Context, Window};

use super::{Page, Place, Shell};
use crate::views::side_panel::{self, Shown};

impl Shell {
    pub(super) fn side_panel(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let narrow = self.settings.sidebar_narrow;
        let list = self.address_list(narrow, window, cx);
        let favorites = self.favorite_list(narrow, cx);
        let inbox = self.inbox.read(cx);
        let accounts = self.book.accounts();
        let shown = Shown {
            narrow,
            none: accounts.is_empty(),
            known: self.book.broken().is_none(),
            page: self.page,
            current: self.current_entry(cx),
            unread: accounts.iter().map(|a| inbox.unread(a.id)).sum(),
            later: self.later.read(cx).count(),
            drafts: self.drafts.read(cx).count(),
            outgoing: self.outbox.pending().count(),
            favorites,
            list,
        };
        side_panel::side_panel(shown, window, cx)
    }

    fn current_entry(&self, cx: &Context<Self>) -> Option<Page> {
        let narrowed = match self.page {
            Page::Inbox => *self.inbox.read(cx).place() != Place::All,
            Page::Drafts => self.drafts_of.is_some(),
            Page::Start | Page::Outbox | Page::Later | Page::Design => false,
        };
        (!narrowed && !self.composing()).then_some(self.page)
    }
}
