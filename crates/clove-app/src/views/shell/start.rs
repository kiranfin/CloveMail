//! The start page in the window: making it, showing it and doing what it asks for.

use std::{path::PathBuf, sync::Arc};

use clove_core::compose::Answer;
use gpui_kit::{AppContext as _, Context, Entity, Window};

use super::{Page, Place, Shell};
use crate::views::{
    later::Later,
    start_page::{Asked, StartPage},
};

impl Shell {
    /// The start page, whose changes and wishes the window follows.
    pub(super) fn make_start(
        database: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<StartPage> {
        let start = cx.new(|cx| StartPage::new(database, cx));
        cx.observe(&start, |_, _, cx| cx.notify()).detach();
        Self::hear_start(&start, window, cx);
        start
    }

    /// So that the keys of the start page work from the start.
    pub(super) fn focus_start(&self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.book.accounts().is_empty() {
            self.start
                .update(cx, |start, cx| start.take_keys(window, cx));
        }
    }

    /// Does what the start page asks the window for.
    fn hear_start(start: &Entity<StartPage>, window: &mut Window, cx: &mut Context<Self>) {
        cx.subscribe_in(start, window, |this, _, asked, window, cx| match asked {
            Asked::Read(key) => {
                this.page = Page::Inbox;
                this.writing.leave();
                this.inbox.update(cx, |inbox, cx| {
                    inbox.reveal(*key, cx);
                    inbox.take_keys(window, cx);
                });
                cx.notify();
            }
            Asked::Reply(key) => this.answer_mail(Answer::Reply, *key, window, cx),
            Asked::Day(key) => this.ask_day(*key, window, cx),
            Asked::Aside => this.later.update(cx, Later::refresh),
            Asked::Sent(folder, key) => {
                this.show_mails(Place::Folder(folder.clone()), cx);
                this.inbox.update(cx, |inbox, cx| {
                    inbox.seek(*key, cx);
                    inbox.take_keys(window, cx);
                });
            }
            Asked::Waiting(kind, mails) => {
                let place = Place::Waiting(*kind, Arc::clone(mails));
                this.show_mails(place, cx);
                this.inbox
                    .update(cx, |inbox, cx| inbox.take_keys(window, cx));
            }
        })
        .detach();
    }

    pub(in crate::views) fn show_start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.page = Page::Start;
        self.writing.leave();
        self.start.update(cx, |start, cx| {
            start.refresh(cx);
            start.take_keys(window, cx);
        });
        cx.notify();
    }
}
