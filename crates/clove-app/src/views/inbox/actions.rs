//! What is done with the picked mails: it shows at once, and the sync takes it to the server
//! when it can.

use std::{collections::HashSet, sync::Arc};

use clove_core::mail::{AccountId, Action, FolderId, MessageKey};
use clove_store::{Applied, ListedMail, MailStore};
use gpui_kit::{Context, ScrollStrategy, Window};

use super::{Inbox, Load, undo::Said};

/// What a round of actions changed.
#[derive(Default)]
struct Outcome {
    marked: Vec<(MessageKey, bool)>,
    /// What left its folder, with where it can go back to.
    left: Vec<MessageKey>,
    back: Vec<(MessageKey, AccountId, FolderId)>,
    accounts: HashSet<AccountId>,
}

impl Inbox {
    pub(super) fn mail(&self, key: MessageKey) -> Option<&ListedMail> {
        let Load::Ready(mails) = &self.load else {
            return None;
        };
        mails.iter().find(|mail| mail.key == key)
    }

    /// The picked mail and whether it was read, `None` while several are picked.
    pub(crate) fn picked(&self) -> Option<(MessageKey, bool)> {
        if !self.selection.marked.is_empty() {
            return None;
        }
        let mail = self.mail(self.selection.cursor?)?;
        Some((mail.key, mail.seen))
    }

    /// Whether every picked mail was read.
    pub(crate) fn picked_seen(&self) -> bool {
        let mut picked = self.picked_keys().into_iter();
        picked.all(|key| self.mail(key).is_some_and(|mail| mail.seen))
    }

    /// Does something with the picked mails.
    pub(crate) fn act(&mut self, action: Action, cx: &mut Context<Self>) {
        let keys = self.picked_keys();
        self.act_on(&keys, action, cx);
    }

    /// Puts the keyboard on the list, so that its keys go on after a click elsewhere.
    pub(crate) fn take_keys(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
    }

    /// Marks the picked mails as read, or back as unread if all are read.
    pub(crate) fn toggle_seen(&mut self, cx: &mut Context<Self>) {
        self.act(Action::SetSeen(!self.picked_seen()), cx);
    }

    /// Writes something for each of the mails: `change` says what became of one, `None` if it
    /// was left out. `false` in the second place if it failed.
    fn write(
        &self,
        keys: &[MessageKey],
        change: impl Fn(&mut MailStore, &ListedMail) -> clove_store::Result<Option<Applied>>,
    ) -> (Outcome, bool) {
        let mut outcome = Outcome::default();
        let store = MailStore::open(&self.database);
        let written = store.and_then(|mut store| {
            for &key in keys {
                let Some(mail) = self.mail(key) else { continue };
                let Some(applied) = change(&mut store, mail)? else {
                    continue;
                };
                match applied {
                    Applied::Unchanged => {}
                    Applied::Marked => outcome.marked.push((key, !mail.seen)),
                    Applied::Gone => outcome.left.push(key),
                    Applied::Moved { from } => {
                        outcome.left.push(key);
                        outcome.back.push((key, mail.account, from));
                    }
                }
                outcome.accounts.insert(mail.account);
            }
            Ok(())
        });
        if let Err(error) = &written {
            tracing::warn!(%error, "a change was not saved");
        }
        (outcome, written.is_ok())
    }

    pub(crate) fn act_on(&mut self, keys: &[MessageKey], action: Action, cx: &mut Context<Self>) {
        let written = self.write(keys, |store, mail| {
            if action == Action::SetSeen(mail.seen) || self.place.forbids(action).is_some() {
                return Ok(None);
            }
            let applied = store.apply(mail.key, action)?;
            Ok(Some(applied).filter(|&applied| applied != Applied::Unchanged))
        });
        self.follow_written(keys, written, Said::Action(action), cx);
    }

    /// Takes the user's word on whether the mails are spam.
    pub(crate) fn say_spam(&mut self, keys: &[MessageKey], spam: bool, cx: &mut Context<Self>) {
        // The mark changes even where nothing moves, so every one counts as changed.
        let written = self.write(keys, |store, mail| store.say_spam(mail.key, spam).map(Some));
        self.follow_written(keys, written, Said::Spam(spam), cx);
    }

    /// Has the list and the server follow what was written.
    fn follow_written(
        &mut self,
        keys: &[MessageKey],
        (outcome, saved): (Outcome, bool),
        said: Said,
        cx: &mut Context<Self>,
    ) {
        self.not_saved = !saved;
        if outcome.accounts.is_empty() {
            cx.notify();
            return;
        }
        self.send(&outcome.accounts);
        // The watching sends what waits for the inbox, sent mails and drafts only.
        for (account, folder) in self.unwatched_of(keys) {
            drop(self.servers.check_folder(account, folder));
        }
        self.changes += 1;
        for (key, seen) in outcome.marked {
            self.mark(key, seen);
        }
        self.take_away(&outcome.left);
        self.offer_undo(said, outcome.left.len(), outcome.back, cx);
        self.narrow(cx);
        self.refresh(cx);
        cx.notify();
    }

    pub(super) fn send(&self, accounts: &HashSet<AccountId>) {
        for &account in accounts {
            self.servers.push(account);
        }
    }

    fn mark(&mut self, key: MessageKey, seen: bool) {
        let Load::Ready(mails) = &mut self.load else {
            return;
        };
        let mails = Arc::make_mut(mails);
        let Some(mail) = mails.iter_mut().find(|mail| mail.key == key) else {
            return;
        };
        mail.seen = seen;
        // A result lies in any folder; the next read counts them.
        if self.search.is_some() {
            return;
        }
        let count = match self.place.folder() {
            Some(folder) => self.folder_unread.entry(folder.id).or_default(),
            None => self.unread.entry(mail.account).or_default(),
        };
        *count = if seen {
            count.saturating_sub(1)
        } else {
            *count + 1
        };
    }

    /// Takes moved mails off the list. If the one the keys are on goes, the next one that
    /// stays is picked, or the one above at the end.
    fn take_away(&mut self, keys: &[MessageKey]) {
        // A mail that moved is still found, so it stays.
        if keys.is_empty() || self.search.is_some() {
            return;
        }
        for &key in keys {
            if self.mail(key).is_some_and(|mail| !mail.seen) {
                self.mark(key, true);
            }
        }
        let listed = self.listed_keys();
        let gone: HashSet<MessageKey> = keys.iter().copied().collect();
        if let Some(cursor) = self.selection.cursor.filter(|key| gone.contains(key))
            && let Some(row) = listed.iter().position(|&one| one == cursor)
        {
            let stays = |key: &&MessageKey| !gone.contains(key);
            let below = listed[row..].iter().find(stays);
            let next = below.or_else(|| listed[..row].iter().rfind(stays));
            self.selection.only(next.copied());
            self.scroll.scroll_to_item(row, ScrollStrategy::Nearest);
        }
        if let Load::Ready(mails) = &self.load {
            let rest = mails.iter().filter(|mail| !gone.contains(&mail.key));
            self.load = Load::Ready(rest.cloned().collect());
        }
    }
}
