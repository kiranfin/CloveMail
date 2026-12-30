//! The mails that were put aside: kept up to date for the side panel, and their page.

mod draw;

use std::{path::PathBuf, time::Duration};

use clove_core::mail::{Account, MessageKey};
use clove_store::{MailStore, Snooze, Snoozed};
use gpui_kit::{AppContext as _, Context, EventEmitter};

use crate::{accounts::AccountBook, clock::Clock};

/// How often it looks, so that a mail whose time has come is back without a restart.
const LOOK: Duration = Duration::from_secs(5);

/// A mail began to wait or stopped, so that the other pages have to read anew.
pub(crate) struct Changed;

/// The mails that wait.
pub(crate) struct Later {
    database: PathBuf,
    clock: Clock,
    accounts: Vec<Account>,
    /// `None` until they were read once.
    mails: Option<Vec<Snoozed>>,
    failed: bool,
    reading: bool,
    /// Something changed while reading.
    stale: bool,
}

impl EventEmitter<Changed> for Later {}

impl Later {
    pub(crate) fn new(database: PathBuf, cx: &mut Context<Self>) -> Self {
        cx.spawn(async move |page, cx| {
            loop {
                cx.background_executor().timer(LOOK).await;
                // The window is closing if the page is gone.
                if page.update(cx, Self::refresh).is_err() {
                    break;
                }
            }
        })
        .detach();
        Self {
            database,
            clock: Clock::start(cx),
            accounts: Vec::new(),
            mails: None,
            failed: false,
            reading: false,
            stale: false,
        }
    }

    /// How many mails wait.
    pub(crate) fn count(&self) -> usize {
        self.mails.as_ref().map_or(0, Vec::len)
    }

    /// Takes over the addresses and looks again.
    pub(crate) fn follow(&mut self, book: &AccountBook, cx: &mut Context<Self>) {
        self.accounts = book.accounts().to_vec();
        self.refresh(cx);
        cx.notify();
    }

    /// Reads anew, at once or right after the read that is under way.
    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.reading {
            self.stale = true;
            return;
        }
        self.reading = true;
        self.stale = false;
        let database = self.database.clone();
        let now = self.clock.now(cx);
        cx.spawn(async move |page, cx| {
            let found = cx
                .background_spawn(async move { MailStore::open(&database)?.snoozed(now) })
                .await;
            // The window is closing if the page is gone.
            let _ = page.update(cx, |this, cx| {
                this.reading = false;
                if this.stale {
                    this.refresh(cx);
                } else {
                    this.take(found, cx);
                }
            });
        })
        .detach();
    }

    fn take(&mut self, found: clove_store::Result<Vec<Snoozed>>, cx: &mut Context<Self>) {
        match found {
            Ok(found) => {
                if self.mails.as_ref() == Some(&found) && !self.failed {
                    return;
                }
                let keys = |mails: &[Snoozed]| mails.iter().map(|m| m.key).collect::<Vec<_>>();
                let before = self.mails.as_deref().map_or_default(keys);
                if before != keys(&found) {
                    cx.emit(Changed);
                }
                self.failed = false;
                self.mails = Some(found);
            }
            Err(error) => {
                tracing::warn!(%error, "the mails put aside cannot be read");
                self.failed = true;
            }
        }
        cx.notify();
    }

    /// Ends the waiting of a mail now. It comes back as one whose time has come.
    fn bring_back(&mut self, key: MessageKey, cx: &mut Context<Self>) {
        let now = self.clock.now(cx);
        let snooze = Snooze {
            until: now,
            at: now,
        };
        let written =
            MailStore::open(&self.database).and_then(|mut s| s.set_snooze(key, Some(snooze)));
        if let Err(error) = written {
            tracing::warn!(%error, "a mail was not brought back");
            self.failed = true;
        }
        self.refresh(cx);
        cx.notify();
    }
}
