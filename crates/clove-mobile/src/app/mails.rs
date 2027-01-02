//! What a row says about a mail, and which mails are listed.

use clove_core::mail::{Account, AccountId};
use clove_flow::dates::date_label;
use clove_store::{Folder, ListedMail};
use clove_ui::{
    components::{address_color, phone::PhoneMail, symbol_glyph},
    strings,
};
use gpui_kit::{App, Rgba, SharedString};
use jiff::ZonedDateTime;

use super::Phone;

/// `count` as it stands beside a name: nothing for none.
pub(super) fn number(count: usize) -> SharedString {
    if count == 0 {
        return SharedString::default();
    }
    count.to_string().into()
}

/// A number as part of the id of something drawn.
pub(super) fn part(number: i64) -> usize {
    usize::try_from(number.unsigned_abs()).unwrap_or_default()
}

impl Phone {
    pub(super) fn account(&self, id: AccountId) -> Option<&Account> {
        self.book.accounts().iter().find(|account| account.id == id)
    }

    pub(super) fn folder(&self, account: i64, folder: i64) -> Option<&Folder> {
        let folders = self.shelf.folders.get(&AccountId(account))?;
        folders.iter().find(|one| one.id.0 == folder)
    }

    /// The color of an address and its sign.
    pub(super) fn mark(&self, id: AccountId, cx: &App) -> Option<(Rgba, &'static str)> {
        let settings = &self.account(id)?.settings;
        Some((
            address_color(settings.color, cx),
            symbol_glyph(settings.symbol),
        ))
    }

    /// The mails of the current list, once they were read for it.
    pub(super) fn listed(&self) -> &[ListedMail] {
        if self.shelf.of.as_ref() == Some(&self.nav.listing()) {
            &self.shelf.mails
        } else {
            &[]
        }
    }

    /// A row for `mail`, with the sign of its address where the list holds several.
    pub(super) fn row_of(&self, mail: &ListedMail, marked: bool, cx: &App) -> PhoneMail {
        let file = mail.files.first();
        let preview = (!mail.preview.is_empty()).then(|| mail.preview.clone().into());
        PhoneMail {
            sender: mail.from.shown_as().to_owned().into(),
            subject: mail.subject.clone().into(),
            preview,
            file: file.map(|name| name.clone().into()),
            date: date_label(mail.received, &ZonedDateTime::now()).into(),
            mark: marked.then(|| self.mark(mail.account, cx)).flatten(),
            unread: !mail.seen,
            attached: !mail.files.is_empty(),
            starred: mail.flagged,
            unread_word: strings::UNREAD.get(),
        }
    }

    /// How many unread mails the inbox of `account` holds, or all inboxes.
    pub(super) fn unread(&self, account: Option<AccountId>) -> usize {
        match account {
            Some(account) => self.shelf.unread.get(&account).copied().unwrap_or_default(),
            None => self.shelf.unread.values().sum(),
        }
    }
}
