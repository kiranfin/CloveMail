//! What can be done with mails, and what a row says about one.

use clove_core::mail::AddressColor;
use clove_ui::{
    components::{address_color, phone::PhoneMail},
    strings,
};
use gpui_kit::{App, Context, Rgba};

use super::Phone;
use crate::{
    nav::Page,
    sample::{self, ADDRESSES, Mail},
};

/// What happens to mails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Change {
    Archive,
    Trash,
    Read,
}

/// `count` as it stands beside a name: nothing for none.
pub(super) fn number(count: usize) -> gpui_kit::SharedString {
    if count == 0 {
        return gpui_kit::SharedString::default();
    }
    count.to_string().into()
}

/// The color of the address with this number.
pub(super) fn color(address: usize, cx: &App) -> Rgba {
    let colors = [
        AddressColor::Koralle,
        AddressColor::Blau,
        AddressColor::Ocker,
    ];
    address_color(colors[address % colors.len()], cx)
}

/// A row for `mail`, with the sign of its address where the list holds several.
pub(super) fn row_of(mail: &Mail, marked: bool, cx: &App) -> PhoneMail {
    let mark = marked.then(|| {
        (
            color(mail.address, cx),
            ADDRESSES[mail.address % ADDRESSES.len()].glyph,
        )
    });
    PhoneMail {
        sender: mail.sender.into(),
        subject: mail.subject.into(),
        preview: (!mail.preview.is_empty()).then(|| mail.preview.into()),
        file: mail.file.map(Into::into),
        date: mail.date.into(),
        mark,
        unread: mail.unread,
        attached: mail.file.is_some(),
        starred: mail.starred,
        unread_word: strings::UNREAD.get(),
    }
}

impl Phone {
    /// The mails the current page lists.
    pub(super) fn listed(&self) -> Vec<&Mail> {
        let (folder, address) = match self.nav.page() {
            Page::Inbox(address) => (sample::INBOX, *address),
            Page::Folder(name) => (name.as_str(), None),
            _ => return Vec::new(),
        };
        self.mails
            .iter()
            .filter(|mail| mail.folder == folder)
            .filter(|mail| address.is_none_or(|a| a == mail.address))
            .collect()
    }

    /// The mails that hold what was typed into the search.
    pub(super) fn found(&self) -> Vec<&Mail> {
        let wanted = self.nav.query.trim().to_lowercase();
        if wanted.is_empty() {
            return Vec::new();
        }
        let holds = |words: &str| words.to_lowercase().contains(&wanted);
        self.mails
            .iter()
            .filter(|mail| holds(mail.sender) || holds(mail.subject))
            .collect()
    }

    /// How many unread mails the inbox of `address` holds, or all inboxes.
    pub(super) fn unread(&self, address: Option<usize>) -> usize {
        self.mails
            .iter()
            .filter(|mail| mail.unread && mail.folder == sample::INBOX)
            .filter(|mail| address.is_none_or(|a| a == mail.address))
            .count()
    }

    /// Marks the mail as read, as opening it does.
    pub(super) fn read(&mut self, id: u32) {
        if let Some(mail) = self.mails.iter_mut().find(|mail| mail.id == id) {
            mail.unread = false;
        }
    }

    /// Changes the mails with these numbers and offers the way back.
    pub(super) fn change(&mut self, ids: &[u32], change: Change, cx: &mut Context<Self>) {
        let before = self.mails.clone();
        for mail in self.mails.iter_mut().filter(|mail| ids.contains(&mail.id)) {
            match change {
                Change::Archive => mail.folder = sample::ARCHIVE,
                Change::Trash => mail.folder = sample::TRASH,
                Change::Read => mail.unread = false,
            }
        }
        let words = match change {
            Change::Archive => strings::PHONE_ARCHIVED,
            Change::Trash => strings::PHONE_TRASHED,
            Change::Read => strings::PHONE_MARKED_READ,
        };
        self.nav.picked.clear();
        self.say(words, Some(before), cx);
        self.changed(cx);
    }

    /// Takes the last change back.
    pub(super) fn undo(&mut self, cx: &mut Context<Self>) {
        if let Some(before) = self.note.take().and_then(|note| note.undo) {
            self.mails = before;
            cx.notify();
        }
    }
}
