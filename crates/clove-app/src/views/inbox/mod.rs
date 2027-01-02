//! The bundled inbox: what it holds, which address it is narrowed to and which mail is
//! picked. The mails are read away from the window thread, so that tens of thousands of them
//! never make it stop.

mod actions;
mod chips;
mod drag;
mod keys;
mod list;
mod menu;
mod paging;
mod picking;
mod place;
mod reading;
mod results;
mod search;
mod selection;
mod spam;
mod states;
mod undo;

use std::{collections::HashMap, path::PathBuf, sync::Arc};

use clove_core::mail::{Account, AccountId, Action, FolderId, MessageKey};
use clove_store::{Folder, ListedMail};
use clove_sync::{SyncError, SyncState};
use gpui_kit::{AppContext as _, Context, Entity, FocusHandle, Task, UniformListScrollHandle};

pub(crate) use clove_flow::dates::{date_label, full_date, long_date};
pub(crate) use clove_flow::folders::{folder_glyph, folder_label, folder_title};
pub(crate) use drag::DraggedMails;
pub(crate) use keys::target as row_after;
pub(crate) use menu::{EmptyWanted, MoveAsked, RuleWanted};
pub(crate) use place::{FolderPlace, Place};

use super::reader::{Reader, RuleAsked, Shown, SpamAsked, SpamState};
use crate::{
    accounts::{AccountBook, Broken},
    clock::Clock,
    components::OpenMenu,
    services::Servers,
};

/// How far the reading is.
enum Load {
    /// Nothing was read yet.
    Waiting,
    /// The mails as last read.
    Ready(Arc<[ListedMail]>),
    /// Nothing could be read.
    Failed,
}

/// What became of the look at an opened folder.
enum Check {
    /// It is under way.
    Running,
    /// It is done, and what it found is being read.
    Landing,
    /// It failed.
    Failed(SyncError),
}

/// The list of mails: the inboxes, or one folder.
pub(crate) struct Inbox {
    database: PathBuf,
    clock: Clock,
    servers: Arc<dyn Servers>,
    accounts: Vec<Account>,
    states: HashMap<AccountId, SyncState>,
    broken: Option<Broken>,
    place: Place,
    load: Load,
    /// Which of the mails read are listed, by their place.
    listed: Vec<usize>,
    /// How many of the listed mails may have a row so far.
    room: usize,
    /// Set while the end of the list loads the next rows.
    loading: Option<Task<()>>,
    unread: HashMap<AccountId, usize>,
    /// The folders of each address as last read.
    folders: HashMap<AccountId, Vec<Folder>>,
    folder_unread: HashMap<FolderId, usize>,
    check: Option<Check>,
    /// Counts the places that were shown, so that a late read of another is dropped.
    turn: u64,
    selection: selection::Selection,
    /// A mail to pick as soon as it is listed.
    sought: Option<MessageKey>,
    /// The last move, while it can be taken back.
    undo: Option<undo::Undo>,
    /// Counts the offers, so that the end of an old one leaves a newer one.
    offers: u64,
    reading: bool,
    /// Something changed while reading.
    stale: bool,
    scroll: UniformListScrollHandle,
    /// Counts the places shown, so that each one's rows come in anew.
    shows: u64,
    focus: FocusHandle,
    /// Where the picked mail is read.
    reader: Entity<Reader>,
    /// The search, while it is open.
    search: Option<search::Search>,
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
        let reader = cx.new(|cx| Reader::new(database.clone(), Arc::clone(&servers), cx));
        // Opening a mail reads it, once its content is on screen.
        cx.subscribe(&reader, |this, _, &Shown(key), cx| {
            this.act_on(&[key], Action::SetSeen(true), cx);
        })
        .detach();
        cx.subscribe(&reader, |this, _, &SpamAsked(key), cx| {
            this.say_spam(&[key], false, cx);
        })
        .detach();
        cx.subscribe(&reader, |_, _, &RuleAsked(key), cx| {
            cx.emit(RuleWanted(key));
        })
        .detach();
        Self {
            reader,
            search: None,
            servers,
            menu: None,
            changes: 0,
            not_saved: false,
            database,
            clock: Clock::start(cx),
            accounts: Vec::new(),
            states: HashMap::new(),
            broken: None,
            place: Place::All,
            folders: HashMap::new(),
            folder_unread: HashMap::new(),
            check: None,
            turn: 0,
            load: Load::Waiting,
            listed: Vec::new(),
            room: paging::PAGE,
            loading: None,
            unread: HashMap::new(),
            selection: selection::Selection::default(),
            sought: None,
            undo: None,
            offers: 0,
            reading: false,
            stale: false,
            scroll: UniformListScrollHandle::new(),
            shows: 0,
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
        if self.place.account().is_some_and(|only| !self.knows(only)) {
            self.show(Place::All, cx);
        }
        self.narrow(cx);
        self.refresh(cx);
        cx.notify();
    }

    /// Lists what is at `place`. An opened folder is looked at, also when it is shown
    /// already.
    pub(crate) fn show(&mut self, place: Place, cx: &mut Context<Self>) {
        if self.place != place {
            let mails = |place: &Place| {
                let folder = place.folder().map(|folder| folder.id);
                let kind = match place {
                    Place::Waiting(_, keys) => Some(Arc::clone(keys)),
                    _ => None,
                };
                (folder, matches!(place, Place::Search), kind)
            };
            let other_mails = mails(&self.place) != mails(&place);
            if place != Place::Search {
                self.end_search(cx);
            }
            self.place = place;
            self.shows += 1;
            self.selection = selection::Selection::default();
            self.check = None;
            if other_mails {
                self.load = Load::Waiting;
                self.restart(cx);
            }
            self.narrow(cx);
            self.scroll_to_start();
        }
        if !matches!(self.check, Some(Check::Running)) {
            self.check_opened(cx);
        }
        cx.notify();
    }

    pub(crate) fn place(&self) -> &Place {
        &self.place
    }

    /// The address whose mails are listed.
    pub(crate) fn only(&self) -> Option<AccountId> {
        self.place.account()
    }

    /// The folders of an address, none before its first sync.
    pub(crate) fn folders(&self, account: AccountId) -> &[Folder] {
        self.folders.get(&account).map_or(&[], Vec::as_slice)
    }

    /// How many mails of a folder are unread.
    pub(crate) fn folder_unread(&self, folder: FolderId) -> usize {
        self.folder_unread.get(&folder).copied().unwrap_or_default()
    }

    /// Goes back to the inbox of the address if the shown folder is gone, and takes over a
    /// new name or use of it.
    fn follow_folder(&mut self, cx: &mut Context<Self>) {
        let Some(shown) = self.place.folder() else {
            return;
        };
        let found = self
            .folders(shown.account)
            .iter()
            .find(|f| f.id == shown.id);
        let Some(found) = found else {
            let account = shown.account;
            self.show(Place::Address(account), cx);
            return;
        };
        let (role, name) = (found.role, clove_flow::folders::last_level(found));
        if let Place::Folder(shown) = &mut self.place {
            shown.role = role;
            shown.name = name;
        }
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
            self.selection.only(None);
            self.open_picked(cx);
            return;
        };
        let wanted = |mail: &ListedMail| match self.place.account() {
            Some(only) => mail.account == only,
            None => self.knows(mail.account),
        };
        self.listed = (0..mails.len()).filter(|&i| wanted(&mails[i])).collect();
        let listed = self.listed_keys();
        self.selection.keep(&listed);
        self.pick_sought();
        self.open_picked(cx);
    }

    /// Opens the field that looks through the open mail.
    pub(crate) fn find_in_mail(&mut self, window: &mut gpui_kit::Window, cx: &mut Context<Self>) {
        self.reader
            .update(cx, |reader, cx| reader.open_find(window, cx));
    }

    /// Has the reader show what is picked, or nothing while several are or boxes are shown.
    fn open_picked(&mut self, cx: &mut Context<Self>) {
        let picked = self.picked().and_then(|(key, _)| {
            let mail = self.mail(key)?;
            let account = self.accounts.iter().find(|a| a.id == mail.account)?;
            let spam = if self.in_spam_folder(key) {
                SpamState::Folder
            } else if mail.spam {
                SpamState::Marked
            } else {
                SpamState::Clean
            };
            Some((key, account.clone(), spam))
        });
        self.reader.update(cx, |reader, cx| reader.show(picked, cx));
    }
}
