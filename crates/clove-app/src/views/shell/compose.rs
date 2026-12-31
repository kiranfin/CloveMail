//! The mails being written: one tab each, opening and closing them, their server copies and
//! the list of drafts.

use std::time::Duration;

use clove_core::{
    compose::{Draft, DraftId, new_mail_sender, resigned},
    mail::AccountId,
};
use clove_store::{ListedDraft, MailStore, SavedDraft};
use clove_sync::DraftUpload;
use gpui_kit::{AppContext as _, Context, Entity, FocusHandle, ScrollHandle, Subscription, Window};

use super::{
    super::composer::{Closed, Composer, ComposerEvent},
    Page, Shell,
    discard::Question,
    server_draft::Taking,
};
use crate::strings;

/// How long a word about a draft stays on screen.
const NOTE_STAYS: Duration = Duration::from_secs(8);

/// One open mail.
pub(super) struct Tab {
    pub(super) composer: Entity<Composer>,
    _heard: Subscription,
}

/// What the shell keeps about writing.
#[derive(Default)]
pub(super) struct Writing {
    pub(super) tabs: Vec<Tab>,
    /// The tab on screen; `None` while a page of the side panel is.
    pub(super) front: Option<usize>,
    pub(super) scroll: ScrollHandle,
    /// The saved drafts, `None` if they cannot be read.
    pub(super) drafts: Option<Vec<SavedDraft>>,
    /// The drafts only the server has.
    pub(super) elsewhere: Vec<ListedDraft>,
    /// Such a draft while the user is asked whether to open it.
    pub(super) taking: Option<Taking>,
    /// The draft the user is asked about, and where the keyboard of the question is.
    pub(super) asking: Option<(Question, FocusHandle)>,
    /// A word about something that happened by itself.
    pub(super) note: Option<strings::Text>,
    /// A mail is fetched to be answered.
    pub(super) fetching: bool,
}

impl Writing {
    pub(super) fn composer(&self) -> Option<&Entity<Composer>> {
        let tab = self.tabs.get(self.front?)?;
        Some(&tab.composer)
    }

    pub(super) fn leave(&mut self) {
        self.front = None;
    }
}

impl Shell {
    /// Writes a new mail from the address that is picked, else the last one.
    pub(super) fn new_mail(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        let identities = self.book.identities();
        let chosen = self
            .inbox
            .read(cx)
            .only()
            .filter(|_| self.page == Page::Inbox);
        let last = self.settings.last_sender.map(AccountId);
        let Some(sender) = new_mail_sender(&identities, chosen, last) else {
            return;
        };
        let mut draft = Draft::new(sender.account, sender.address.clone());
        self.sign(&mut draft);
        self.open_tab(None, draft, false, window, cx);
    }

    /// Puts the signature of the sender into a mail that is begun.
    pub(super) fn sign(&self, draft: &mut Draft) {
        let signature = self.book.sending(draft.account).signature;
        if let Some(text) = resigned(&draft.text, "", &signature) {
            draft.text = text;
        }
    }

    /// Whether a question or a dialog has the keyboard.
    pub(super) fn busy(&self) -> bool {
        self.dialog.is_some()
            || self.writing.asking.is_some()
            || self.writing.taking.is_some()
            || self.sending.is_some()
            || self.quit.is_some()
    }

    /// Brings a saved draft to the front, opening it first if it has no tab.
    pub(crate) fn open_draft(&mut self, id: DraftId, window: &mut Window, cx: &mut Context<Self>) {
        let open = self
            .writing
            .tabs
            .iter()
            .position(|tab| tab.composer.read(cx).id() == Some(id));
        if let Some(index) = open {
            self.close_modals();
            self.show_tab(index, window, cx);
            return;
        }
        let found = MailStore::open(&self.database).and_then(|store| {
            let server = store.server_draft(id)?.is_some();
            Ok(store.draft(id)?.map(|draft| (draft, server)))
        });
        match found {
            Ok(Some((draft, on_server))) => {
                self.open_tab(Some(id), draft, on_server, window, cx);
            }
            Ok(None) => self.reload_drafts(cx),
            Err(error) => {
                tracing::warn!(%error, "a draft cannot be opened");
                self.writing.drafts = None;
                cx.notify();
            }
        }
    }

    pub(super) fn open_tab(
        &mut self,
        id: Option<DraftId>,
        draft: Draft,
        on_server: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let database = self.database.clone();
        let senders = self.book.senders();
        let composer =
            cx.new(|cx| Composer::new(database, senders, id, draft, on_server, window, cx));
        let heard = cx.subscribe(&composer, |this, composer, event, cx| match event {
            ComposerEvent::Changed => this.reload_drafts(cx),
            ComposerEvent::Upload(id) => this.upload(*id, Some(composer), cx),
        });
        self.close_modals();
        self.writing.tabs.push(Tab {
            composer,
            _heard: heard,
        });
        self.show_tab(self.writing.tabs.len() - 1, window, cx);
    }

    pub(super) fn show_tab(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.writing.tabs.get(index) else {
            return;
        };
        tab.composer
            .update(cx, |composer, cx| composer.take_keys(window, cx));
        self.writing.front = Some(index);
        self.writing.scroll.scroll_to_item(index);
        cx.notify();
    }

    /// Takes the tab off the strip; its neighbor comes to the front if it was there.
    pub(super) fn remove_tab(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.writing.tabs.remove(index);
        let front = self.writing.front.take();
        let left = self.writing.tabs.len();
        match front {
            Some(front) if front == index && left > 0 => {
                self.show_tab(index.min(left - 1), window, cx);
            }
            Some(front) if front != index => {
                self.writing.front = Some(front - usize::from(front > index));
            }
            _ => self.focus.focus(window, cx),
        }
        cx.notify();
    }

    /// Saves the draft of a tab and closes it.
    pub(super) fn close_tab(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.writing.tabs.get(index) else {
            return;
        };
        let composer = tab.composer.clone();
        let account = composer.read(cx).account();
        match composer.update(cx, Composer::close) {
            Closed::Upload(id) => self.upload(id, None, cx),
            Closed::Discarded => self.book.servers().tidy(),
            Closed::Nothing => {}
        }
        self.remember_sender(account, cx);
        self.remove_tab(index, window, cx);
        self.reload_drafts(cx);
    }

    /// Ctrl+W.
    pub(super) fn close_front(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(front) = self
            .writing
            .front
            .filter(|_| !self.busy() && !self.covered())
        {
            self.close_tab(front, window, cx);
        }
    }

    /// Writes all open drafts, for a window that closes.
    pub(super) fn save_drafts(&mut self, cx: &mut Context<Self>) {
        for tab in &self.writing.tabs {
            tab.composer.update(cx, Composer::save);
        }
    }

    /// Has the server copy renewed and takes in how it went.
    fn upload(&mut self, id: DraftId, composer: Option<Entity<Composer>>, cx: &mut Context<Self>) {
        let answer = self.book.servers().upload_draft(id);
        let composer = composer.map(|composer| composer.downgrade());
        cx.spawn(async move |shell, cx| {
            // No answer means the window or the sync is going away.
            let Ok(outcome) = answer.await else {
                return;
            };
            if let Some(composer) = composer {
                let _ = composer.update(cx, |composer, cx| {
                    composer.uploaded(outcome.is_ok(), cx);
                });
            }
            if outcome == Ok(DraftUpload::KeptBoth) {
                let _ = shell.update(cx, |shell, cx| {
                    shell.tell(strings::DRAFT_KEPT_BOTH, cx);
                });
            }
        })
        .detach();
    }

    pub(super) fn tell(&mut self, words: strings::Text, cx: &mut Context<Self>) {
        self.writing.note = Some(words);
        cx.notify();
        cx.spawn(async move |shell, cx| {
            cx.background_executor().timer(NOTE_STAYS).await;
            let _ = shell.update(cx, |shell, cx| {
                shell.writing.note = None;
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn reload_drafts(&mut self, cx: &mut Context<Self>) {
        let read = MailStore::open(&self.database)
            .and_then(|store| Ok((store.drafts()?, store.server_drafts()?)));
        let read = read.inspect_err(|error| tracing::warn!(%error, "the drafts cannot be read"));
        let (drafts, elsewhere) = match read {
            Ok((drafts, elsewhere)) => (Some(drafts), elsewhere),
            Err(_) => (None, Vec::new()),
        };
        self.writing.drafts = drafts;
        self.writing.elsewhere = elsewhere;
        cx.notify();
    }

    /// After an account changed: tabs of one that is gone close, the others learn of it.
    pub(super) fn follow_accounts(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let accounts = self.book.accounts().to_vec();
        let senders = self.book.senders();
        let gone: Vec<_> = (0..self.writing.tabs.len())
            .rev()
            .filter(|&index| {
                let account = self.writing.tabs[index].composer.read(cx).account();
                accounts.iter().all(|a| a.id != account)
            })
            .collect();
        for index in gone {
            self.remove_tab(index, window, cx);
        }
        for tab in &self.writing.tabs {
            tab.composer
                .update(cx, |composer, cx| composer.follow(&senders, window, cx));
        }
        self.reload_drafts(cx);
        self.look_at_outbox(window, cx);
    }

    pub(super) fn remember_sender(&mut self, account: AccountId, cx: &mut Context<Self>) {
        if self.settings.last_sender != Some(account.0) {
            self.set_last_sender(account, cx);
        }
    }
}
