//! The menu of the right button on a row. It acts on the picked mails if the row is one of
//! them, else on that row alone.

use clove_core::mail::{AccountId, Action, MessageKey};
use clove_store::MailStore;
use gpui_kit::{Context, EventEmitter, Pixels, Point, Window};

use super::Inbox;
use crate::{
    components::{MenuItem, MenuLine, OpenMenu},
    strings,
};

/// The user wants to choose a folder for these mails.
pub(crate) struct MoveAsked(pub(crate) Vec<MessageKey>);

impl EventEmitter<MoveAsked> for Inbox {}

/// The user wants a rule for mails like this one.
pub(crate) struct RuleWanted(pub(crate) MessageKey);

impl EventEmitter<RuleWanted> for Inbox {}

/// The user wants the trash of an address emptied.
pub(crate) struct EmptyWanted(pub(crate) AccountId);

impl EventEmitter<EmptyWanted> for Inbox {}

impl Inbox {
    fn lines(&self, keys: &[MessageKey], cx: &Context<Self>) -> Vec<MenuLine> {
        let inbox = cx.entity().downgrade();
        let item = |label: strings::Text, shortcut: &str, action: Action| {
            let (inbox, keys) = (inbox.clone(), keys.to_vec());
            let item = MenuItem::new(label, move |_, cx| {
                // The window is closing if the inbox is gone; then there is nothing to do.
                let _ = inbox.update(cx, |this, cx| this.act_on(&keys, action, cx));
            });
            MenuLine::Item(item.shortcut(Some(shortcut.to_owned().into())))
        };
        let seen = keys
            .iter()
            .all(|&key| self.mail(key).is_some_and(|m| m.seen));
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
        if self.account_of(keys).is_some() {
            let (inbox, keys) = (inbox.clone(), keys.to_vec());
            let choose = MenuItem::new(strings::MOVE, move |_, cx| {
                // The window is closing if the inbox is gone.
                let _ = inbox.update(cx, |_, cx| cx.emit(MoveAsked(keys.clone())));
            });
            let choose = choose.shortcut(Some(strings::MOVE_KEYS.into()));
            lines.push(MenuLine::Item(choose));
        }
        lines.push(self.spam_line(keys, cx));
        if let &[key] = keys {
            let inbox = inbox.clone();
            let rule = MenuItem::new(strings::FROM_MAIL, move |_, cx| {
                // The window is closing if the inbox is gone.
                let _ = inbox.update(cx, |_, cx| cx.emit(RuleWanted(key)));
            });
            lines.push(MenuLine::Item(rule));
            lines.extend(self.await_line(key, cx));
        }
        lines
    }

    /// To start or end the waiting for an answer, for a sent mail.
    fn await_line(&self, key: MessageKey, cx: &Context<Self>) -> Option<MenuLine> {
        let read = MailStore::open(&self.database).and_then(|store| store.awaits(key));
        let waits = read
            .inspect_err(|error| tracing::warn!(%error, "a sent mail cannot be looked at"))
            .ok()??;
        let label = if waits {
            strings::AWAIT_NO_MORE
        } else {
            strings::AWAIT_REPLY
        };
        let inbox = cx.entity().downgrade();
        let item = MenuItem::new(label, move |_, cx| {
            // The window is closing if the inbox is gone.
            let _ = inbox.update(cx, |this, cx| this.set_awaited(key, !waits, cx));
        });
        Some(MenuLine::Item(item))
    }

    fn set_awaited(&mut self, key: MessageKey, waits: bool, cx: &mut Context<Self>) {
        let written =
            MailStore::open(&self.database).and_then(|mut store| store.set_awaited(key, waits));
        if let Err(error) = &written {
            tracing::warn!(%error, "the waiting for an answer was not saved");
        }
        self.not_saved = written.is_err();
        cx.notify();
    }

    fn spam_line(&self, keys: &[MessageKey], cx: &Context<Self>) -> MenuLine {
        let spam = !self.counts_as_spam(keys);
        let label = if spam {
            strings::SPAM
        } else {
            strings::NOT_SPAM
        };
        let (inbox, keys) = (cx.entity().downgrade(), keys.to_vec());
        let item = MenuItem::new(label, move |_, cx| {
            // The window is closing if the inbox is gone.
            let _ = inbox.update(cx, |this, cx| this.say_spam(&keys, spam, cx));
        });
        MenuLine::Item(item.shortcut(Some(strings::SPAM_KEY.into())))
    }

    pub(super) fn open_menu(
        &mut self,
        key: MessageKey,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.mail(key).is_none() {
            return;
        }
        let keys = if self.selection.contains(key) {
            self.picked_keys()
        } else {
            vec![key]
        };
        let lines = self.lines(&keys, cx);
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
