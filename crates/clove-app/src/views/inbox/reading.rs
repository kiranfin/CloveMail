//! Reading the database away from the window thread, and looking at a folder that was opened.

use std::{
    collections::{HashMap, HashSet},
    path::Path,
    time::Duration,
};

use clove_core::{
    mail::{AccountId, FolderId, MessageKey},
    search::SearchQuery,
};
use clove_store::{Folder, ListedMail, MailStore};
use clove_sync::{ConnectError, SyncError};
use gpui_kit::{AppContext as _, Context};
use std::sync::{Arc, atomic::AtomicBool};

use super::{Check, FolderPlace, Inbox, Load, Place, search::Hit};

/// How many results of a search are listed.
pub(super) const FOUND_SHOWN: usize = 200;

/// The least time between two reads, as a first sync has news for every mail.
const PAUSE: Duration = Duration::from_millis(500);

/// What was read from the database.
pub(super) struct Read {
    mails: Vec<ListedMail>,
    unread: HashMap<AccountId, usize>,
    folders: HashMap<AccountId, Vec<Folder>>,
    folder_unread: HashMap<FolderId, usize>,
    /// What a search knows of its mails, and how many fit.
    found: Option<(HashMap<MessageKey, Hit>, usize)>,
}

/// Which mails are listed.
enum Wanted {
    Inboxes,
    Folder(FolderId),
    Search(SearchQuery, Vec<MessageKey>, Arc<AtomicBool>),
    /// Those of the inboxes that are among these.
    Chosen(Arc<[MessageKey]>),
}

/// The mails that are wanted, and for a search what else is known of them.
type Mails = (Vec<ListedMail>, Option<(HashMap<MessageKey, Hit>, usize)>);

fn mails(store: &MailStore, wanted: &Wanted, now: i64) -> clove_store::Result<Mails> {
    Ok(match wanted {
        Wanted::Inboxes => (store.inbox(now)?, None),
        Wanted::Folder(folder) => (store.folder_mails(*folder)?, None),
        Wanted::Chosen(keys) => {
            let mut mails = store.inbox(now)?;
            let keys: HashSet<MessageKey> = keys.iter().copied().collect();
            mails.retain(|mail| keys.contains(&mail.key));
            (mails, None)
        }
        Wanted::Search(query, also, stop) => {
            let found = store.search_with(query, also, FOUND_SHOWN, stop)?;
            let hits = found.mails.iter().map(|one| {
                let hit = Hit {
                    folder: one.folder,
                    has_attachments: one.has_attachments,
                };
                (one.mail.key, hit)
            });
            let hits = hits.collect();
            let mails = found.mails.into_iter().map(|one| one.mail).collect();
            (mails, Some((hits, found.total)))
        }
    })
}

/// The mails that are wanted, and what the side panel shows.
fn read(database: &Path, wanted: &Wanted, now: i64) -> clove_store::Result<Read> {
    let store = MailStore::open(database)?;
    let (mails, found) = mails(&store, wanted, now)?;
    let mut folders = HashMap::new();
    for account in store.accounts()? {
        folders.insert(account.id, store.folders(account.id)?);
    }
    Ok(Read {
        mails,
        unread: store.unread(now)?.into_iter().collect(),
        folders,
        folder_unread: store.folder_unread()?.into_iter().collect(),
        found,
    })
}

impl Inbox {
    /// Reads anew at once, and drops whatever is still being read.
    pub(super) fn restart(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        self.reading = false;
        self.refresh(cx);
    }

    /// Reads the mails anew, at once or right after the read that is under way.
    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.broken.is_some() {
            return;
        }
        if self.reading {
            self.stale = true;
            return;
        }
        self.reading = true;
        self.stale = false;
        let (database, changes, turn) = (self.database.clone(), self.changes, self.turn);
        let wanted = self.wanted();
        let now = self.clock.now(cx);
        cx.spawn(async move |inbox, cx| {
            let found = cx
                .background_spawn(async move { read(&database, &wanted, now) })
                .await;
            // The window is closing if the inbox is gone; then there is nothing to do.
            let taken = inbox.update(cx, |this, cx| {
                if this.turn != turn {
                    return false;
                }
                if this.changes == changes {
                    this.take(found, cx);
                } else {
                    this.stale = true;
                }
                true
            });
            if !matches!(taken, Ok(true)) {
                return;
            }
            cx.background_executor().timer(PAUSE).await;
            let _ = inbox.update(cx, |this, cx| {
                if this.turn != turn {
                    return;
                }
                this.reading = false;
                if this.stale {
                    this.refresh(cx);
                }
            });
        })
        .detach();
    }

    /// Reads anew because mails were put aside or came back.
    pub(crate) fn reread(&mut self, cx: &mut Context<Self>) {
        self.refresh(cx);
    }

    fn wanted(&self) -> Wanted {
        if let Some(search) = &self.search {
            let stop = Arc::clone(&search.stop);
            return Wanted::Search(search.query.clone(), search.also.clone(), stop);
        }
        match &self.place {
            Place::Folder(folder) => Wanted::Folder(folder.id),
            Place::Waiting(_, keys) => Wanted::Chosen(Arc::clone(keys)),
            _ => Wanted::Inboxes,
        }
    }

    fn take(&mut self, found: clove_store::Result<Read>, cx: &mut Context<Self>) {
        match found {
            Ok(found) => {
                self.load = Load::Ready(found.mails.into());
                self.unread = found.unread;
                self.folders = found.folders;
                self.folder_unread = found.folder_unread;
                if let Some(search) = &mut self.search
                    && let Some((hits, total)) = found.found
                {
                    search.hits = hits;
                    search.total = (!search.query.is_empty()).then_some(total);
                }
                if matches!(self.check, Some(Check::Landing)) {
                    self.check = None;
                }
                self.follow_folder(cx);
            }
            Err(error) => {
                tracing::warn!(%error, "the mails cannot be read");
                // What was read before stays on screen.
                // What an earlier search found would pass for the answer.
                if !matches!(self.load, Load::Ready(_)) || self.search.is_some() {
                    self.load = Load::Failed;
                }
            }
        }
        self.narrow(cx);
        cx.notify();
    }

    /// Has the shown folder looked at, where nothing else keeps it up to date.
    pub(super) fn check_opened(&mut self, cx: &mut Context<Self>) {
        let Some(folder) = self.place.folder().filter(|folder| folder.unwatched()) else {
            return;
        };
        let folder: FolderPlace = folder.clone();
        let answer = self.servers.check_folder(folder.account, folder.id);
        self.check = Some(Check::Running);
        cx.spawn(async move |inbox, cx| {
            // No answer comes where the sync is gone.
            let outcome = answer
                .await
                .unwrap_or(Err(SyncError::Connect(ConnectError::Lost)));
            // The window is closing if the inbox is gone.
            let _ = inbox.update(cx, |this, cx| {
                if this.place.folder().map(|shown| shown.id) != Some(folder.id) {
                    return;
                }
                this.check = Some(match outcome {
                    Ok(()) => Check::Landing,
                    Err(error) => Check::Failed(error),
                });
                this.restart(cx);
                cx.notify();
            });
        })
        .detach();
    }
}
