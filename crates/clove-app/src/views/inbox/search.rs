//! The search: the list shows what it finds across every address and folder, and everything
//! that can be done with mails works there too.

use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use clove_core::{
    mail::{AccountId, FolderId, MessageKey},
    search::SearchQuery,
};
use gpui_kit::{AppContext as _, Context, Entity, ScrollStrategy, Subscription, Window};

use super::{Inbox, Load, Place, selection::Selection};
use crate::views::search::{SearchAsked, SearchBar};

/// What else is known of a mail that was found.
#[derive(Debug, Clone, Copy)]
pub(super) struct Hit {
    pub(super) folder: FolderId,
    pub(super) has_attachments: bool,
}

/// Whether the servers were asked as well.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ServerSearch {
    NotAsked,
    Running,
    Done,
    Failed,
}

/// A search that is open.
pub(super) struct Search {
    pub(super) bar: Entity<SearchBar>,
    /// Where the list was before.
    back: Place,
    pub(super) query: SearchQuery,
    pub(super) hits: HashMap<MessageKey, Hit>,
    /// How many mails fit, `None` while the first answer is on its way.
    pub(super) total: Option<usize>,
    /// What the servers found.
    pub(super) also: Vec<MessageKey>,
    /// Set once what runs for this query is not wanted any more.
    pub(super) stop: Arc<AtomicBool>,
    pub(super) server: ServerSearch,
    _asked: Subscription,
    _drawn: Subscription,
}

impl Search {
    fn renew(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.stop = Arc::default();
        self.also.clear();
        self.server = ServerSearch::NotAsked;
    }
}

impl Drop for Search {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Inbox {
    /// The field of the open search.
    pub(crate) fn search_bar(&self) -> Option<Entity<SearchBar>> {
        self.search.as_ref().map(|search| search.bar.clone())
    }

    /// Opens the search, or goes back into its field.
    pub(crate) fn open_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(search) = &self.search {
            search.bar.update(cx, |bar, cx| bar.focus(window, cx));
            return;
        }
        let bar = cx.new(|cx| SearchBar::new(window, cx));
        let asked = cx.subscribe_in(&bar, window, |this, _, asked, window, cx| {
            this.on_search(*asked, window, cx);
        });
        let drawn = cx.observe(&bar, |_, _, cx| cx.notify());
        let back = std::mem::replace(&mut self.place, Place::Search);
        bar.update(cx, |bar, cx| bar.focus(window, cx));
        self.search = Some(Search {
            bar,
            back,
            query: SearchQuery::default(),
            hits: HashMap::new(),
            total: None,
            also: Vec::new(),
            stop: Arc::default(),
            server: ServerSearch::NotAsked,
            _asked: asked,
            _drawn: drawn,
        });
        self.selection = Selection::default();
        self.check = None;
        self.load = Load::Ready(Arc::from([]));
        // Whatever is still read for the list before must not land here.
        self.turn += 1;
        self.reading = false;
        self.narrow(cx);
        cx.notify();
    }

    /// Goes back to what was listed before.
    pub(crate) fn close_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(back) = self.search.as_ref().map(|search| search.back.clone()) {
            self.show(back, cx);
            self.take_keys(window, cx);
        }
    }

    /// Drops the search, once the list shows something else.
    pub(super) fn end_search(&mut self, cx: &mut Context<Self>) {
        self.search = None;
        self.reader.update(cx, |reader, cx| {
            reader.searched(&SearchQuery::default(), cx);
        });
    }

    fn on_search(&mut self, asked: SearchAsked, window: &mut Window, cx: &mut Context<Self>) {
        match asked {
            SearchAsked::Changed => self.search_changed(cx),
            SearchAsked::Close => self.close_search(window, cx),
            SearchAsked::Step { down } => self.step(down, cx),
            SearchAsked::Enter => {
                if self.picked().is_none() {
                    self.step(true, cx);
                }
                self.take_keys(window, cx);
                cx.notify();
            }
        }
    }

    /// Picks the result below or above, the first one while none is picked.
    fn step(&mut self, down: bool, cx: &mut Context<Self>) {
        let listed = self.listed_keys();
        let at = listed
            .iter()
            .position(|&key| Some(key) == self.selection.cursor);
        let row = match at {
            None => 0,
            Some(at) if down => (at + 1).min(listed.len().saturating_sub(1)),
            Some(at) => at.saturating_sub(1),
        };
        if let Some(&key) = listed.get(row) {
            self.select(key, gpui_kit::Modifiers::none(), cx);
            self.scroll.scroll_to_item(row, ScrollStrategy::Nearest);
        }
    }

    fn search_changed(&mut self, cx: &mut Context<Self>) {
        let Some(search) = &mut self.search else {
            return;
        };
        search.query = search.bar.read(cx).query(cx);
        search.renew();
        let query = search.query.clone();
        self.reader
            .update(cx, |reader, cx| reader.searched(&query, cx));
        if query.is_empty() {
            search.hits.clear();
            search.total = None;
            self.load = Load::Ready(Arc::from([]));
            self.turn += 1;
            self.reading = false;
            self.narrow(cx);
        } else {
            // What was found before stays until the new answer is there.
            self.restart(cx);
        }
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    /// Asks the server of every address for the words.
    pub(super) fn search_servers(&mut self, cx: &mut Context<Self>) {
        let Some(search) = &mut self.search else {
            return;
        };
        search.server = ServerSearch::Running;
        let stop = Arc::clone(&search.stop);
        let answers: Vec<_> = self
            .accounts
            .iter()
            .map(|account| {
                let query = search.query.clone();
                self.servers.search(account.id, query, Arc::clone(&stop))
            })
            .collect();
        cx.spawn(async move |inbox, cx| {
            let (mut found, mut failed) = (Vec::new(), false);
            for answer in answers {
                // No answer comes where the sync is gone.
                match answer.await {
                    Ok(Ok(keys)) => found.extend(keys),
                    Ok(Err(_)) | Err(_) => failed = true,
                }
            }
            // The window is closing if the inbox is gone.
            let _ = inbox.update(cx, |this, cx| {
                let search = this.search.as_mut();
                let Some(search) = search.filter(|search| Arc::ptr_eq(&search.stop, &stop)) else {
                    return;
                };
                search.also = found;
                search.server = if failed {
                    ServerSearch::Failed
                } else {
                    ServerSearch::Done
                };
                this.restart(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// In which folder a listed mail lies, where the place alone does not say.
    pub(crate) fn folder_of(&self, key: MessageKey) -> Option<FolderId> {
        match &self.search {
            Some(search) => search.hits.get(&key).map(|hit| hit.folder),
            None => self.place.folder().map(|folder| folder.id),
        }
    }

    /// The folders among those of `keys` that nothing watches, so that a change there has
    /// to be taken to the server now.
    pub(super) fn unwatched_of(&self, keys: &[MessageKey]) -> Vec<(AccountId, FolderId)> {
        let Some(search) = &self.search else {
            let folder = self.place.folder().filter(|folder| folder.unwatched());
            return folder
                .map(|folder| (folder.account, folder.id))
                .into_iter()
                .collect();
        };
        let mut found: Vec<(AccountId, FolderId)> = Vec::new();
        for key in keys {
            let Some(hit) = search.hits.get(key) else {
                continue;
            };
            let all = self.folders.iter();
            let place =
                all.flat_map(|(&account, folders)| folders.iter().map(move |f| (account, f)));
            let unwatched = place
                .filter(|(_, folder)| {
                    folder.id == hit.folder && super::place::unwatched(folder.role)
                })
                .map(|(account, folder)| (account, folder.id));
            for one in unwatched {
                if !found.contains(&one) {
                    found.push(one);
                }
            }
        }
        found
    }
}
