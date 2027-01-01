//! What is done with the picked mails: it shows at once, and the sync takes it to the server
//! when it can.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use clove_core::mail::{AccountId, Action, FolderId, MessageKey};
use clove_store::{Applied, ListedMail, MailStore};
use gpui_kit::{App, Context, ScrollStrategy, Window};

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

    /// The picked mail and whether it was read, `None` while several are picked or the rows
    /// have boxes.
    pub(crate) fn picked(&self) -> Option<(MessageKey, bool)> {
        if self.selection.picking || !self.selection.marked.is_empty() {
            return None;
        }
        let mail = self.mail(self.selection.cursor?)?;
        Some((mail.key, mail.seen))
    }

    /// The listed mails among `keys`, in the order of the list. One walk through the list,
    /// however many are picked: looking for each one by itself stops the window when all
    /// mails of a large mailbox are picked.
    pub(super) fn mails_of(&self, keys: &[MessageKey]) -> impl Iterator<Item = &ListedMail> {
        let wanted: HashSet<MessageKey> = keys.iter().copied().collect();
        let mails: &[ListedMail] = match &self.load {
            Load::Ready(mails) => mails,
            _ => &[],
        };
        mails.iter().filter(move |mail| wanted.contains(&mail.key))
    }

    /// Whether every picked mail was read.
    pub(crate) fn picked_seen(&self) -> bool {
        self.mails_of(&self.picked_keys()).all(|mail| mail.seen)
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

    /// Whether the open mail has the keyboard.
    pub(crate) fn reader_has_keys(&self, window: &Window, cx: &App) -> bool {
        self.reader.read(cx).has_keys(window, cx)
    }

    /// Puts the keyboard on the open mail. `false` if none is open.
    pub(crate) fn focus_reader(&self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let one = self.picked().is_some();
        one && self
            .reader
            .update(cx, |reader, cx| reader.take_keys(window, cx))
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
            for mail in self.mails_of(keys) {
                let key = mail.key;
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
        self.mark(&outcome.marked);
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

    /// Takes over which mails are read now, and counts them.
    fn mark(&mut self, marked: &[(MessageKey, bool)]) {
        let Load::Ready(mails) = &mut self.load else {
            return;
        };
        if marked.is_empty() {
            return;
        }
        let marked: HashMap<MessageKey, bool> = marked.iter().copied().collect();
        // A result lies in any folder; the next read counts them.
        let counted = self.search.is_none();
        let folder = self.place.folder().map(|folder| folder.id);
        for mail in Arc::make_mut(mails) {
            let Some(&seen) = marked.get(&mail.key).filter(|&&seen| seen != mail.seen) else {
                continue;
            };
            mail.seen = seen;
            if !counted {
                continue;
            }
            let count = match folder {
                Some(folder) => self.folder_unread.entry(folder).or_default(),
                None => self.unread.entry(mail.account).or_default(),
            };
            *count = if seen {
                count.saturating_sub(1)
            } else {
                *count + 1
            };
        }
    }

    /// Takes moved mails off the list. If the one the keys are on goes, the next one that
    /// stays is picked, or the one above at the end.
    fn take_away(&mut self, keys: &[MessageKey]) {
        // A mail that moved is still found, so it stays.
        if keys.is_empty() || self.search.is_some() {
            return;
        }
        let unread = self.mails_of(keys).filter(|mail| !mail.seen);
        let read: Vec<_> = unread.map(|mail| (mail.key, true)).collect();
        self.mark(&read);
        let listed = self.listed_keys();
        let gone: HashSet<MessageKey> = keys.iter().copied().collect();
        if let Some(cursor) = self.selection.cursor.filter(|key| gone.contains(key))
            && let Some(row) = listed.iter().position(|&one| one == cursor)
        {
            let stays = |key: &&MessageKey| !gone.contains(key);
            let below = listed[row..].iter().find(stays);
            let next = below.or_else(|| listed[..row].iter().rfind(stays));
            self.selection.move_to(next.copied());
            self.scroll.scroll_to_item(row, ScrollStrategy::Nearest);
        }
        if let Load::Ready(mails) = &self.load {
            let rest = mails.iter().filter(|mail| !gone.contains(&mail.key));
            self.load = Load::Ready(rest.cloned().collect());
        }
    }
}
