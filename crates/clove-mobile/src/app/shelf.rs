//! What is read from the database for the shown list and the side panel, away from the
//! window thread.

use std::{collections::HashMap, path::Path, sync::atomic::AtomicBool, time::Duration};

use clove_core::{
    mail::{AccountId, FolderId},
    search::SearchQuery,
};
use clove_store::{Folder, ListedMail, MailStore};
use gpui_kit::{AppContext as _, Context};
use jiff::ZonedDateTime;

use super::Phone;
use crate::{day::Day, nav::Page};

/// The least time between two reads, as a first fetch has news for every mail.
const PAUSE: Duration = Duration::from_millis(500);

/// How many results of a search are listed.
const FOUND_SHOWN: usize = 200;

/// What was read.
#[derive(Default)]
pub(super) struct Shelf {
    /// The page the mails are of, `None` before the first read.
    pub(super) of: Option<Page>,
    pub(super) mails: Vec<ListedMail>,
    /// The group of each mail.
    pub(super) days: Vec<Day>,
    pub(super) folders: HashMap<AccountId, Vec<Folder>>,
    /// Unread mails in the inbox of each address.
    pub(super) unread: HashMap<AccountId, usize>,
    /// The last read did not work.
    pub(super) failed: bool,
}

/// How the reading stands.
#[derive(Default)]
pub(super) struct Reading {
    running: bool,
    /// Something changed while it ran.
    stale: bool,
    /// Goes up when another list is wanted, so that an older read is dropped.
    turn: u64,
}

fn mails(
    store: &MailStore,
    page: &Page,
    query: &str,
    now: i64,
) -> clove_store::Result<Vec<ListedMail>> {
    Ok(match page {
        Page::Folder { folder, .. } => store.folder_mails(FolderId(*folder))?,
        Page::Search => {
            let query = SearchQuery::parse(query);
            let never = AtomicBool::new(false);
            let found = store.search_with(&query, &[], FOUND_SHOWN, &never)?;
            found.mails.into_iter().map(|one| one.mail).collect()
        }
        Page::Inbox(Some(account)) => {
            let mut mails = store.inbox(now)?;
            mails.retain(|mail| mail.account.0 == *account);
            mails
        }
        _ => store.inbox(now)?,
    })
}

fn read(
    database: &Path,
    page: Page,
    query: &str,
    now: &ZonedDateTime,
) -> clove_store::Result<Shelf> {
    let store = MailStore::open(database)?;
    let seconds = now.timestamp().as_second();
    let mails = mails(&store, &page, query, seconds)?;
    let days = mails
        .iter()
        .map(|mail| Day::of(mail.received, now))
        .collect();
    let mut folders = HashMap::new();
    for account in store.accounts()? {
        folders.insert(account.id, store.folders(account.id)?);
    }
    Ok(Shelf {
        of: Some(page),
        days,
        mails,
        folders,
        unread: store.unread(seconds)?.into_iter().collect(),
        failed: false,
    })
}

impl Phone {
    /// Reads anew at once, and drops whatever is still being read.
    pub(super) fn restart(&mut self, cx: &mut Context<Self>) {
        self.reading.turn += 1;
        self.reading.running = false;
        self.refresh(cx);
    }

    /// Reads anew, at once or right after the read that is under way.
    pub(super) fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.book.broken().is_some() {
            return;
        }
        if self.reading.running {
            self.reading.stale = true;
            return;
        }
        self.reading.running = true;
        self.reading.stale = false;
        let turn = self.reading.turn;
        let database = self.device.database.clone();
        let (page, query) = (self.nav.listing(), self.nav.query.clone());
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_spawn(
                    async move { read(&database, page, &query, &ZonedDateTime::now()) },
                )
                .await;
            // The app is closing if the view is gone; then there is nothing to do.
            let taken = this.update(cx, |this, cx| {
                if this.reading.turn != turn {
                    return false;
                }
                this.take(found, cx);
                true
            });
            if !matches!(taken, Ok(true)) {
                return;
            }
            cx.background_executor().timer(PAUSE).await;
            let _ = this.update(cx, |this, cx| {
                if this.reading.turn != turn {
                    return;
                }
                this.reading.running = false;
                if this.reading.stale {
                    this.refresh(cx);
                }
            });
        })
        .detach();
    }

    fn take(&mut self, found: clove_store::Result<Shelf>, cx: &mut Context<Self>) {
        match found {
            Ok(new) => self.shelf = new,
            Err(error) => {
                tracing::warn!(%error, "the mails cannot be read");
                // What was read before stays on screen.
                self.shelf.failed = true;
            }
        }
        cx.notify();
    }
}
