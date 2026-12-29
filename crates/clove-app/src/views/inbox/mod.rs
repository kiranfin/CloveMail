//! The bundled inbox: what it holds, which address it is narrowed to and which mail is
//! picked. The mails are read away from the window thread, so that tens of thousands of them
//! never make it stop.

mod date;
mod keys;
mod list;
mod states;

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use clove_core::mail::{Account, AccountId, MessageKey};
use clove_store::{ListedMail, MailStore};
use clove_sync::SyncState;
use gpui_kit::{AppContext as _, Context, FocusHandle, ScrollStrategy, UniformListScrollHandle};

use crate::accounts::{AccountBook, Broken};

/// The least time between two reads, as a first sync has news for every mail.
const PAUSE: Duration = Duration::from_millis(500);

/// What was read from the database.
struct Read {
    mails: Vec<ListedMail>,
    unread: HashMap<AccountId, usize>,
}

fn read(database: &Path) -> clove_store::Result<Read> {
    let store = MailStore::open(database)?;
    Ok(Read {
        mails: store.inbox()?,
        unread: store.unread()?.into_iter().collect(),
    })
}

/// How far the reading is.
enum Load {
    /// Nothing was read yet.
    Waiting,
    /// The mails as last read.
    Ready(Arc<[ListedMail]>),
    /// Nothing could be read.
    Failed,
}

/// The inbox of all addresses.
pub(crate) struct Inbox {
    database: PathBuf,
    accounts: Vec<Account>,
    states: HashMap<AccountId, SyncState>,
    broken: Option<Broken>,
    /// The address the list is narrowed to.
    only: Option<AccountId>,
    load: Load,
    /// Which of the mails read are listed, by their place.
    listed: Vec<usize>,
    unread: HashMap<AccountId, usize>,
    selected: Option<MessageKey>,
    reading: bool,
    /// Something changed while reading.
    stale: bool,
    scroll: UniformListScrollHandle,
    focus: FocusHandle,
}

impl Inbox {
    pub(crate) fn new(database: PathBuf, cx: &mut Context<Self>) -> Self {
        Self {
            database,
            accounts: Vec::new(),
            states: HashMap::new(),
            broken: None,
            only: None,
            load: Load::Waiting,
            listed: Vec::new(),
            unread: HashMap::new(),
            selected: None,
            reading: false,
            stale: false,
            scroll: UniformListScrollHandle::new(),
            focus: cx.focus_handle().tab_stop(true),
        }
    }

    /// Takes over the addresses and what the sync says, and reads the mails anew.
    pub(crate) fn follow(&mut self, book: &AccountBook, cx: &mut Context<Self>) {
        self.accounts = book.accounts().to_vec();
        self.broken = book.broken();
        let states = self.accounts.iter();
        self.states = states
            .filter_map(|account| Some((account.id, book.state(account.id)?)))
            .collect();
        if self.only.is_some_and(|only| !self.knows(only)) {
            self.only = None;
        }
        self.narrow();
        self.refresh(cx);
        cx.notify();
    }

    /// Lists the mails of one address, or of all.
    pub(crate) fn show(&mut self, only: Option<AccountId>, cx: &mut Context<Self>) {
        if self.only != only {
            self.only = only;
            self.selected = None;
            self.narrow();
            self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        }
        cx.notify();
    }

    pub(crate) fn only(&self) -> Option<AccountId> {
        self.only
    }

    /// How many mails of an address are unread.
    pub(crate) fn unread(&self, account: AccountId) -> usize {
        self.unread.get(&account).copied().unwrap_or_default()
    }

    fn knows(&self, id: AccountId) -> bool {
        self.accounts.iter().any(|account| account.id == id)
    }

    /// Picks the mails to list. Those of an address that was just removed may still be
    /// there until the next read.
    fn narrow(&mut self) {
        let Load::Ready(mails) = &self.load else {
            self.listed.clear();
            return;
        };
        let wanted = |mail: &ListedMail| match self.only {
            Some(only) => mail.account == only,
            None => self.knows(mail.account),
        };
        self.listed = (0..mails.len()).filter(|&i| wanted(&mails[i])).collect();
    }

    /// Reads the mails anew, at once or right after the read that is under way.
    fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.broken.is_some() {
            return;
        }
        if self.reading {
            self.stale = true;
            return;
        }
        self.reading = true;
        self.stale = false;
        let database = self.database.clone();
        cx.spawn(async move |inbox, cx| {
            let found = cx.background_spawn(async move { read(&database) }).await;
            // The window is closing if the inbox is gone; then there is nothing to do.
            if inbox.update(cx, |this, cx| this.take(found, cx)).is_err() {
                return;
            }
            cx.background_executor().timer(PAUSE).await;
            let _ = inbox.update(cx, |this, cx| {
                this.reading = false;
                if this.stale {
                    this.refresh(cx);
                }
            });
        })
        .detach();
    }

    fn take(&mut self, found: clove_store::Result<Read>, cx: &mut Context<Self>) {
        match found {
            Ok(found) => {
                self.load = Load::Ready(found.mails.into());
                self.unread = found.unread;
            }
            Err(error) => {
                tracing::warn!(%error, "the mails cannot be read");
                // What was read before stays on screen.
                if !matches!(self.load, Load::Ready(_)) {
                    self.load = Load::Failed;
                }
            }
        }
        self.narrow();
        cx.notify();
    }
}
