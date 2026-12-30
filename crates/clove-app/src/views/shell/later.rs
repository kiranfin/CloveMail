//! The mails put aside in the window: their page, the calendar, and reading anew when one
//! leaves or comes back.

use std::path::PathBuf;

use clove_core::mail::MessageKey;
use gpui_kit::{AppContext as _, Context, Entity, Window};

use super::{Page, Shell};
use crate::views::{
    day_dialog::{DayDialog, DayPicked},
    inbox::Inbox,
    later::{Changed, Later},
    start_page::{StartPage, local},
};

impl Shell {
    /// The mails put aside, which the other pages follow.
    pub(super) fn make_later(database: PathBuf, cx: &mut Context<Self>) -> Entity<Later> {
        let later = cx.new(|cx| Later::new(database, cx));
        // The side panel shows their number.
        cx.observe(&later, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&later, |this, _, _: &Changed, cx| {
            this.start.update(cx, StartPage::refresh);
            this.inbox.update(cx, Inbox::reread);
        })
        .detach();
        later
    }

    pub(in crate::views) fn show_later(&mut self, cx: &mut Context<Self>) {
        self.page = Page::Later;
        self.writing.leave();
        self.later.update(cx, Later::refresh);
        cx.notify();
    }

    /// Opens the calendar for a mail of the start page.
    pub(super) fn ask_day(&mut self, key: MessageKey, window: &mut Window, cx: &mut Context<Self>) {
        let now = local(self.outbox.clock.now(cx));
        let dialog = cx.new(|cx| DayDialog::new(key, now, window, cx));
        let done = cx.subscribe_in(&dialog, window, |this, dialog, event, window, cx| {
            let &DayPicked(day) = event;
            let key = dialog.read(cx).key;
            this.day_dialog = None;
            this.start.update(cx, |start, cx| {
                start.take_keys(window, cx);
                if let Some(day) = day {
                    start.snooze_to(key, day, cx);
                }
            });
            cx.notify();
        });
        self.day_dialog = Some((dialog, done));
        cx.notify();
    }
}
