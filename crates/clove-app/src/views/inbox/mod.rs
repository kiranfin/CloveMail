//! The bundled inbox: what it holds, which address it is narrowed to and which mail is
//! picked. The mails are read away from the window thread, so that tens of thousands of them
//! never make it stop.

mod actions;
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

use clove_core::mail::{Account, AccountId, Action, MessageKey};
use clove_store::{ListedMail, MailStore};
use clove_sync::SyncState;
use gpui_kit::{
    AppContext as _, Context, Entity, FocusHandle, ScrollStrategy, UniformListScrollHandle,
};

pub(crate) use date::{date_label, full_date, long_date};

use super::reader::{Reader, Shown};
use crate::{
    accounts::{AccountBook, Broken},
    components::OpenMenu,
    services::Servers,
};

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
    servers: Arc<dyn Servers>,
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
    /// Where the picked mail is read.
    reader: Entity<Reader>,
    /// The menu of a row, while it is open.
    menu: Option<OpenMenu>,
    /// How many changes the user made, so that a read from before one is not taken.
    changes: u64,
    /// The last change could not be written.
    not_saved: bool,
}

impl Inbox {
    pub(crate) fn new(
        database: PathBuf,
        servers: Arc<dyn Servers>,
        cx: &mut Context<Self>,
    ) -> Self {
        let reader = cx.new(|_| Reader::new(database.clone(), Arc::clone(&servers)));
        // Opening a mail reads it, once its content is on screen.
        cx.subscribe(&reader, |this, _, &Shown(key), cx| {
            this.act_on(key, Action::SetSeen(true), cx);
        })
        .detach();
        Self {
            reader,
            servers,
            menu: None,
            changes: 0,
            not_saved: false,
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
        self.narrow(cx);
        self.refresh(cx);
        cx.notify();
    }

    /// Lists the mails of one address, or of all.
    pub(crate) fn show(&mut self, only: Option<AccountId>, cx: &mut Context<Self>) {
        if self.only != only {
            self.only = only;
            self.selected = None;
            self.narrow(cx);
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
    /// there until the next read. A picked mail that is not listed any more is let go.
    fn narrow(&mut self, cx: &mut Context<Self>) {
        let Load::Ready(mails) = &self.load else {
            self.listed.clear();
            self.selected = None;
            self.open_picked(cx);
            return;
        };
        let wanted = |mail: &ListedMail| match self.only {
            Some(only) => mail.account == only,
            None => self.knows(mail.account),
        };
        self.listed = (0..mails.len()).filter(|&i| wanted(&mails[i])).collect();
        let mut listed = self.listed.iter().map(|&i| mails[i].key);
        if !listed.any(|key| Some(key) == self.selected) {
            self.selected = None;
        }
        self.open_picked(cx);
    }

    /// Has the reader show what is picked.
    fn open_picked(&mut self, cx: &mut Context<Self>) {
        let picked = self.selected.and_then(|key| {
            let Load::Ready(mails) = &self.load else {
                return None;
            };
            let mail = mails.iter().find(|mail| mail.key == key)?;
            let account = self.accounts.iter().find(|a| a.id == mail.account)?;
            Some((key, account.clone()))
        });
        self.reader.update(cx, |reader, cx| reader.show(picked, cx));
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
        let (database, changes) = (self.database.clone(), self.changes);
        cx.spawn(async move |inbox, cx| {
            let found = cx.background_spawn(async move { read(&database) }).await;
            // The window is closing if the inbox is gone; then there is nothing to do.
            let taken = inbox.update(cx, |this, cx| {
                if this.changes == changes {
                    this.take(found, cx);
                } else {
                    this.stale = true;
                }
            });
            if taken.is_err() {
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
        self.narrow(cx);
        cx.notify();
    }
}
