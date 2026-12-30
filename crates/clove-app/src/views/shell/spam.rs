//! Opening the dialog of the spam filter and following what it changed.

use gpui_kit::{AppContext as _, Context, Window};

use super::Shell;
use crate::views::spam_dialog::{SpamDialog, SpamDone};

impl Shell {
    pub(super) fn open_spam_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (database, accounts) = (self.database.clone(), self.book.accounts().to_vec());
        let dialog = cx.new(|cx| SpamDialog::new(database, accounts, window, cx));
        let done = cx.subscribe_in(&dialog, window, |this, _, done: &SpamDone, window, cx| {
            this.spam_dialog = None;
            this.focus.focus(window, cx);
            if done.changed {
                this.inform_inbox(cx);
            }
            cx.notify();
        });
        self.spam_dialog = Some((dialog, done));
        cx.notify();
    }
}
