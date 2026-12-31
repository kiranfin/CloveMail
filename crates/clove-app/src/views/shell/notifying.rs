//! The messages of Windows in the window: telling the notifier when to look and doing what a
//! click on a message asks for.

use std::{path::PathBuf, sync::Arc, time::Duration};

use clove_sync::SyncState;
use gpui_kit::{AnyElement, AppContext as _, Context, Entity, Window};

use super::Shell;
use crate::{
    components::announcement,
    notifications::{Notifier, Told},
    services::Servers,
    strings,
    views::later::Later,
};

/// How long the word about new mails stays where a screen reader can read it again.
const SAID_STAYS: Duration = Duration::from_secs(8);

/// What is said, without being shown, about mails that came.
#[derive(Default)]
pub(super) struct Arrived {
    number: u64,
    words: Option<String>,
}

impl Arrived {
    pub(super) fn element(&self) -> Option<AnyElement> {
        let words = self.words.clone()?;
        Some(announcement(self.number, words))
    }
}

impl Shell {
    fn say_arrived(&mut self, mails: usize, cx: &mut Context<Self>) {
        let words = match mails {
            1 => strings::ARRIVED_ONE.to_string(),
            mails => format!("{mails} {}", strings::ARRIVED_MANY),
        };
        self.arrived.number += 1;
        self.arrived.words = Some(words);
        cx.notify();
        let number = self.arrived.number;
        cx.spawn(async move |shell, cx| {
            cx.background_executor().timer(SAID_STAYS).await;
            // The window is closing if the shell is gone.
            let _ = shell.update(cx, |shell, cx| {
                if shell.arrived.number == number {
                    shell.arrived.words = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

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
            Told::Arrived(mails) => self.say_arrived(mails, cx),
            Told::NotSaved => {
                self.trouble = Some(strings::ACTION_FAILED);
                cx.notify();
            }
        }
    }
}
