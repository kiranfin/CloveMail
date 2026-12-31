//! What the keys of the window as a whole do: going to a place, fetching, taking back the
//! last action, moving tabs and showing all keys.

use clove_core::mail::Account;
use gpui_kit::{AppContext as _, Context, Div, InteractiveElement as _, Window};

use super::{
    FetchNow, GoTo, NextArea, Page, PreviousArea, Shell, ShowKeys, TabLeft, TabRight, Undo,
};
use crate::{
    strings,
    views::{
        inbox::Inbox,
        keys_overview::{KeysClosed, KeysOverview},
        start_page::StartPage,
    },
};

impl Shell {
    /// Hears the keys of this file.
    pub(super) fn key_actions(element: Div, cx: &mut Context<Self>) -> Div {
        element
            .on_action(cx.listener(Self::go_to_key))
            .on_action(cx.listener(|this, _: &FetchNow, _, cx| this.fetch_now(cx)))
            .on_action(cx.listener(|this, _: &Undo, window, cx| this.undo_last(window, cx)))
            .on_action(cx.listener(|this, _: &NextArea, window, cx| {
                this.step_area(1, window, cx);
            }))
            .on_action(cx.listener(|this, _: &PreviousArea, window, cx| {
                this.step_area(-1, window, cx);
            }))
            .on_action(cx.listener(|this, _: &TabLeft, _, cx| this.shift_tab_by(-1, cx)))
            .on_action(cx.listener(|this, _: &TabRight, _, cx| this.shift_tab_by(1, cx)))
            .on_action(cx.listener(|this, _: &ShowKeys, window, cx| {
                this.toggle_keys(window, cx);
            }))
    }

    /// Ctrl+1 is the start page, Ctrl+2 to 9 the inboxes of the addresses.
    fn go_to_key(&mut self, to: &GoTo, window: &mut Window, cx: &mut Context<Self>) {
        if self.asked() {
            return;
        }
        let Some(place) = usize::from(to.number).checked_sub(2) else {
            self.show_start(window, cx);
            return;
        };
        let Some(account) = self.book.accounts().get(place).map(|a| a.id) else {
            return;
        };
        self.show_inbox(Some(account), cx);
        self.inbox
            .update(cx, |inbox, cx| inbox.take_keys(window, cx));
    }

    /// Looks at every inbox now, and at the folder on screen.
    fn fetch_now(&mut self, cx: &mut Context<Self>) {
        let servers = self.book.servers();
        let inbox = self.inbox.read(cx);
        let ids = self
            .book
            .accounts()
            .iter()
            .map(|account: &Account| account.id);
        for account in ids {
            let folders = inbox.folders(account).iter();
            for folder in folders.filter(|folder| folder.name == "INBOX") {
                // What comes of it is told by the news of the sync.
                drop(servers.check_folder(account, folder.id));
            }
        }
        if self.page == Page::Inbox {
            let place = self.inbox.read(cx).place().clone();
            self.inbox.update(cx, |inbox, cx| inbox.show(place, cx));
        }
        self.tell(strings::FETCHING_NOW, cx);
    }

    /// Takes back what was done last, while that is offered: on the page on screen first,
    /// then elsewhere, and last a mail that waits to be sent.
    fn undo_last(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.asked() || self.covered() {
            return;
        }
        let ticked = self.start.read(cx).offered(cx).is_some();
        let moved = self.inbox.read(cx).moved().is_some();
        if ticked && (self.page == Page::Start || !moved) {
            self.start.update(cx, StartPage::take_back);
        } else if moved {
            self.inbox.update(cx, Inbox::take_back_move);
        } else {
            self.take_back_waiting(window, cx);
        }
    }

    fn shift_tab_by(&mut self, step: isize, cx: &mut Context<Self>) {
        let Some(front) = self.writing.front.filter(|_| !self.covered()) else {
            return;
        };
        if let Some(to) = front.checked_add_signed(step) {
            self.move_tab(front, to, cx);
        }
    }

    fn toggle_keys(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.overview.is_some() {
            self.overview = None;
            self.give_back(window, cx);
        } else if !self.asked() {
            let view = cx.new(KeysOverview::new);
            let closed = cx.subscribe_in(&view, window, |this, _, _: &KeysClosed, window, cx| {
                this.overview = None;
                this.give_back(window, cx);
                cx.notify();
            });
            view.update(cx, |view, cx| view.take_keys(window, cx));
            self.overview = Some((view, closed));
        }
        cx.notify();
    }
}
