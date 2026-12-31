//! The messages of Windows in the window: telling the notifier when to look and doing what a
//! click on a message asks for.

use std::{path::PathBuf, sync::Arc};

use clove_sync::SyncState;
use gpui_kit::{AppContext as _, Context, Entity, Window};

use super::Shell;
use crate::{
    notifications::{Notifier, Told},
    services::Servers,
    strings,
    views::later::Later,
};

impl Shell {
    /// The notifier, whose wishes the window follows.
    pub(super) fn make_notifier(
        database: PathBuf,
        servers: &Arc<dyn Servers>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<Notifier> {
        let servers = Arc::clone(servers);
        let notifier = cx.new(|cx| Notifier::new(database, servers, cx));
        cx.subscribe_in(&notifier, window, |this, _, told, window, cx| {
            this.on_told(told, window, cx);
        })
        .detach();
        notifier
    }

    /// New mails are only there once a folder was looked at.
    pub(super) fn look_for_news(&self, state: SyncState, cx: &mut Context<Self>) {
        if matches!(state, SyncState::UpToDate { .. }) {
            self.notifier.update(cx, Notifier::look);
        }
    }

    fn on_told(&mut self, told: &Told, window: &mut Window, cx: &mut Context<Self>) {
        match *told {
            Told::Open(key) => {
                window.activate_window();
                self.read_mail(key, window, cx);
            }
            Told::Start => {
                window.activate_window();
                self.show_start(window, cx);
            }
            Told::Changed => {
                self.inbox.update(cx, crate::views::inbox::Inbox::refresh);
                self.start
                    .update(cx, crate::views::start_page::StartPage::refresh);
                self.later.update(cx, Later::refresh);
            }
            Told::NotSaved => {
                self.trouble = Some(strings::ACTION_FAILED);
                cx.notify();
            }
        }
    }
}
