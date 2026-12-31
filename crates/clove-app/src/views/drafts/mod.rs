//! The drafts, written here and only on a server: a list with a preview of the picked one.
//! It also counts them for the side panel.

mod list;
mod preview;
mod read;

use std::{path::PathBuf, sync::Arc};

use clove_core::{
    compose::DraftId,
    mail::{Account, AccountId, MessageKey},
};
use clove_store::{ListedDraft, MailStore, SavedDraft, ServerDraft};
use gpui_kit::{
    Context, EventEmitter, FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, Styled as _, UniformListScrollHandle, Window, base::TestSupportExt as _, div, px,
};
use preview::Preview;

use crate::services::Servers;

/// Which draft is picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pick {
    Here(DraftId),
    There(MessageKey),
}

/// One draft of the list.
#[derive(Clone, Copy)]
enum Entry<'a> {
    Here(&'a SavedDraft),
    There(&'a ListedDraft),
}

impl Entry<'_> {
    fn pick(self) -> Pick {
        match self {
            Self::Here(saved) => Pick::Here(saved.id),
            Self::There(listed) => Pick::There(listed.key),
        }
    }

    fn account(self) -> AccountId {
        match self {
            Self::Here(saved) => saved.draft.account,
            Self::There(listed) => listed.account,
        }
    }

    fn changed(self) -> i64 {
        match self {
            Self::Here(saved) => saved.changed,
            Self::There(listed) => listed.changed,
        }
    }
}

/// What the window is asked to do with a draft.
pub(super) enum Asked {
    /// Write on.
    Open(DraftId),
    /// Take over one that only the server has, and write on.
    Take(ListedDraft),
    /// Ask whether to throw it away.
    Discard(DraftId),
    /// The same for one that only the server has.
    DiscardThere(AccountId, ServerDraft),
}

impl EventEmitter<Asked> for Drafts {}

/// The page of drafts.
pub(super) struct Drafts {
    database: PathBuf,
    servers: Arc<dyn Servers>,
    accounts: Vec<Account>,
    /// The address whose drafts are shown, `None` for all.
    only: Option<AccountId>,
    /// `None` if they cannot be read.
    here: Option<Vec<SavedDraft>>,
    there: Vec<ListedDraft>,
    picked: Option<Pick>,
    preview: Option<Preview>,
    scroll: UniformListScrollHandle,
    focus: FocusHandle,
}

impl Drafts {
    pub(super) fn new(
        database: PathBuf,
        servers: Arc<dyn Servers>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            database,
            servers,
            accounts: Vec::new(),
            only: None,
            here: Some(Vec::new()),
            there: Vec::new(),
            picked: None,
            preview: None,
            scroll: UniformListScrollHandle::new(),
            focus: cx.focus_handle().tab_stop(true),
        }
    }

    /// Takes over the addresses.
    pub(super) fn follow(&mut self, accounts: &[Account], cx: &mut Context<Self>) {
        self.accounts = accounts.to_vec();
        cx.notify();
    }

    /// Shows the drafts of all addresses, or of one.
    pub(super) fn show(&mut self, only: Option<AccountId>, cx: &mut Context<Self>) {
        if self.only != only {
            self.only = only;
            self.picked = None;
            self.preview = None;
        }
        self.reload(cx);
    }

    /// Reads the drafts anew.
    pub(super) fn reload(&mut self, cx: &mut Context<Self>) {
        let read = MailStore::open(&self.database)
            .and_then(|store| Ok((store.drafts()?, store.server_drafts()?)));
        let read = read.inspect_err(|error| tracing::warn!(%error, "the drafts cannot be read"));
        let before = self.picks();
        (self.here, self.there) = match read {
            Ok((here, there)) => (Some(here), there),
            Err(_) => (None, Vec::new()),
        };
        self.keep_picked(&before);
        self.look_at_picked(cx);
        cx.notify();
    }

    /// Says that they cannot be read.
    pub(super) fn unreadable(&mut self, cx: &mut Context<Self>) {
        (self.here, self.picked, self.preview) = (None, None, None);
        self.there.clear();
        cx.notify();
    }

    /// How many drafts there are, of all addresses.
    pub(super) fn count(&self) -> usize {
        self.here.as_ref().map_or(0, Vec::len) + self.there.len()
    }

    /// How many an address has.
    pub(super) fn count_of(&self, account: AccountId) -> usize {
        let all = self.all();
        all.filter(|entry| entry.account() == account).count()
    }

    /// Whether the draft that only the server has is still listed.
    pub(super) fn lists(&self, listed: &ListedDraft) -> bool {
        self.there.contains(listed)
    }

    pub(super) fn take_keys(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
    }

    fn all(&self) -> impl Iterator<Item = Entry<'_>> {
        let here = self.here.iter().flatten().map(Entry::Here);
        here.chain(self.there.iter().map(Entry::There))
    }

    /// Those on screen, the newest first.
    fn listed(&self) -> Vec<Entry<'_>> {
        let known = |id| self.accounts.iter().any(|account| account.id == id);
        let mut listed: Vec<_> = self
            .all()
            .filter(|entry| self.only.is_none_or(|only| only == entry.account()))
            .filter(|entry| known(entry.account()))
            .collect();
        listed.sort_by_key(|entry| std::cmp::Reverse(entry.changed()));
        listed
    }

    fn picks(&self) -> Vec<Pick> {
        self.listed().into_iter().map(Entry::pick).collect()
    }

    /// The picked draft, if it is listed.
    fn picked_entry(&self) -> Option<Entry<'_>> {
        let picked = self.picked?;
        self.listed()
            .into_iter()
            .find(|entry| entry.pick() == picked)
    }

    /// If the picked draft is gone, its neighbor is picked, so that the keys go on.
    fn keep_picked(&mut self, before: &[Pick]) {
        let Some(picked) = self.picked else {
            return;
        };
        let now = self.picks();
        if now.contains(&picked) {
            return;
        }
        let at = before.iter().position(|&pick| pick == picked);
        let last = now.len().checked_sub(1);
        self.picked = at.zip(last).map(|(at, last)| now[at.min(last)]);
    }

    fn select(&mut self, pick: Pick, cx: &mut Context<Self>) {
        self.picked = Some(pick);
        self.look_at_picked(cx);
        cx.notify();
    }

    /// Writes on with the picked draft.
    fn open_picked(&self, cx: &mut Context<Self>) {
        match self.picked_entry() {
            Some(Entry::Here(saved)) => cx.emit(Asked::Open(saved.id)),
            Some(Entry::There(listed)) => cx.emit(Asked::Take(listed.clone())),
            None => {}
        }
    }

    fn discard_picked(&self, cx: &mut Context<Self>) {
        match self.picked_entry() {
            Some(Entry::Here(saved)) => cx.emit(Asked::Discard(saved.id)),
            Some(Entry::There(listed)) => {
                cx.emit(Asked::DiscardThere(listed.account, listed.copy));
            }
            None => {}
        }
    }
}

impl Render for Drafts {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let list = self.list_panel(window, cx);
        let beside = self.beside(cx);
        div()
            .id("drafts-page")
            .test_support()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .gap(px(8.))
            .child(div().w(px(list::WIDTH)).flex_shrink_0().child(list))
            .child(div().flex_1().min_w_0().flex().flex_col().child(beside))
    }
}
