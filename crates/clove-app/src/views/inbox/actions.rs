//! What is done with a mail of the list: it shows at once, and the sync takes it to the
//! server when it can.

use std::sync::Arc;

use clove_core::mail::{Action, MessageKey};
use clove_store::{ListedMail, MailStore};
use gpui_kit::{Context, Pixels, Point, ScrollStrategy, Window};

use super::{Inbox, Load};
use crate::{
    components::{MenuItem, MenuLine, OpenMenu},
    strings,
};

impl Inbox {
    fn mail(&self, key: MessageKey) -> Option<&ListedMail> {
        let Load::Ready(mails) = &self.load else {
            return None;
        };
        mails.iter().find(|mail| mail.key == key)
    }

    /// The picked mail and whether it was read.
    pub(crate) fn picked(&self) -> Option<(MessageKey, bool)> {
        let mail = self.mail(self.selected?)?;
        Some((mail.key, mail.seen))
    }

    /// Does something with the picked mail.
    pub(crate) fn act(&mut self, action: Action, cx: &mut Context<Self>) {
        if let Some((key, _)) = self.picked() {
            self.act_on(key, action, cx);
        }
    }

    /// Puts the keyboard on the list, so that its keys go on after a click elsewhere.
    pub(crate) fn take_keys(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
    }

    /// Marks the picked mail as read, or back as unread.
    pub(crate) fn toggle_seen(&mut self, cx: &mut Context<Self>) {
        if let Some((key, seen)) = self.picked() {
            self.act_on(key, Action::SetSeen(!seen), cx);
        }
    }

    pub(super) fn act_on(&mut self, key: MessageKey, action: Action, cx: &mut Context<Self>) {
        let Some(mail) = self.mail(key) else {
            return;
        };
        if action == Action::SetSeen(mail.seen) || self.place.forbids(action).is_some() {
            return;
        }
        let account = mail.account;
        let applied = MailStore::open(&self.database).and_then(|mut s| s.apply(key, action));
        if let Err(error) = applied {
            tracing::warn!(%error, "a change was not saved");
            self.not_saved = true;
            cx.notify();
            return;
        }
        self.not_saved = false;
        self.servers.push(account);
        // The watching sends what waits for the inbox, sent mails and drafts only.
        if let Some(folder) = self.place.folder().filter(|folder| folder.unwatched()) {
            drop(self.servers.check_folder(account, folder.id));
        }
        self.changes += 1;
        match action {
            Action::SetSeen(seen) => self.mark(key, seen),
            Action::Archive | Action::Trash => self.take_away(key),
        }
        self.narrow(cx);
        self.refresh(cx);
        cx.notify();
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

    /// Takes a moved mail off the list. If it was picked, the one below it is picked now, or
    /// the one above at the end.
    fn take_away(&mut self, key: MessageKey) {
        if self.mail(key).is_some_and(|mail| !mail.seen) {
            self.mark(key, true);
        }
        let Load::Ready(mails) = &self.load else {
            return;
        };
        if self.selected == Some(key) {
            let mut listed = self.listed.iter().map(|&i| mails[i].key);
            if let Some(row) = listed.position(|one| one == key) {
                let below = self.listed.get(row + 1);
                let next = below.or_else(|| self.listed.get(row.checked_sub(1)?));
                self.selected = next.map(|&i| mails[i].key);
                self.scroll.scroll_to_item(row, ScrollStrategy::Nearest);
            }
        }
        let rest = mails.iter().filter(|mail| mail.key != key).cloned();
        self.load = Load::Ready(rest.collect());
    }

    /// The menu of the right button on a row.
    pub(super) fn open_menu(
        &mut self,
        key: MessageKey,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(seen) = self.mail(key).map(|mail| mail.seen) else {
            return;
        };
        let inbox = cx.entity().downgrade();
        let item = |label: strings::Text, keys: &str, action: Action| {
            let inbox = inbox.clone();
            let item = MenuItem::new(label, move |_, cx| {
                // The window is closing if the inbox is gone; then there is nothing to do.
                let _ = inbox.update(cx, |this, cx| this.act_on(key, action, cx));
            });
            MenuLine::Item(item.shortcut(Some(keys.to_owned().into())))
        };
        let mark = if seen {
            strings::MARK_UNREAD
        } else {
            strings::MARK_READ
        };
        let mut lines = vec![
            item(mark, strings::SEEN_KEY, Action::SetSeen(!seen)),
            MenuLine::Separator,
        ];
        let moves = [
            (strings::ARCHIVE, strings::ARCHIVE_KEY, Action::Archive),
            (strings::DELETE, strings::DELETE_KEY.get(), Action::Trash),
        ];
        let moves = moves.into_iter();
        let moves = moves.filter(|&(_, _, action)| self.place.forbids(action).is_none());
        lines.extend(moves.map(|(label, keys, action)| item(label, keys, action)));
        // The keyboard goes back to the list, so that the menu returns it there.
        self.focus.focus(window, cx);
        let closed = |this: &mut Self, cx: &mut Context<Self>| {
            this.menu = None;
            cx.notify();
        };
        self.menu = Some(OpenMenu::new(lines, Some(position), closed, window, cx));
        cx.notify();
    }
}
