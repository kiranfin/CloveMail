//! The lines of the inbox and of a folder, and telling the list which of them changed.

use clove_flow::{folders::folder_title, status::sync_status};
use clove_sync::{SyncError, SyncState};
use clove_ui::strings;
use gpui_kit::SharedString;

use super::Phone;
use crate::{day::Day, nav::Page};

/// One line of the list. Equal rows are drawn alike, so that only changed ones are measured
/// again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Row {
    Title(SharedString),
    Chips(Option<i64>, Vec<(i64, usize)>),
    Fetching,
    /// What keeps the mails of an address from coming.
    Status(i64, SharedString),
    Day(Day),
    Mail {
        /// Its place among the listed mails.
        at: usize,
        key: i64,
        unread: bool,
        /// Whether it has a line of preview or a file, which makes an unread one higher.
        more: (bool, bool),
        ticked: Option<bool>,
    },
    /// Nothing there, or nothing read yet.
    Quiet(SharedString),
    /// Room below the last mail, so that it can be pulled above the dock.
    End,
}

impl Phone {
    fn title(&self) -> SharedString {
        if !self.nav.picked.is_empty() {
            let picked = self.nav.picked.len();
            return format!("{picked} {}", strings::PHONE_PICKED.get()).into();
        }
        match self.nav.page() {
            Page::Folder { account, folder } => self
                .folder(*account, *folder)
                .map_or_else(SharedString::default, folder_title),
            _ => strings::INBOX.get().into(),
        }
    }

    /// What is said about the fetching, for the addresses of the current list.
    fn status_rows(&self) -> impl Iterator<Item = Row> {
        let wanted = match self.nav.page() {
            Page::Inbox(account) => *account,
            Page::Folder { account, .. } => Some(*account),
            _ => None,
        };
        self.book.accounts().iter().filter_map(move |account| {
            if wanted.is_some_and(|wanted| wanted != account.id.0) {
                return None;
            }
            let state = self.book.state(account.id)?;
            let said = match state {
                SyncState::UpToDate { .. } | SyncState::FoldersChanged => return None,
                SyncState::Failed(SyncError::DiskFull) => strings::PHONE_STORAGE_FULL.get().into(),
                _ => sync_status(Some(state)),
            };
            let line = format!("{}: {said}", account.settings.name);
            Some(Row::Status(account.id.0, line.into()))
        })
    }

    pub(super) fn rows_now(&self) -> Vec<Row> {
        let picking = !self.nav.picked.is_empty();
        let mut rows = vec![Row::Title(self.title())];
        if let Page::Inbox(address) = self.nav.page()
            && !picking
            && self.book.accounts().len() > 1
        {
            let counts = self.book.accounts().iter();
            let counts = counts.map(|a| (a.id.0, self.unread(Some(a.id))));
            rows.push(Row::Chips(*address, counts.collect()));
        }
        if self.fetching {
            rows.push(Row::Fetching);
        }
        rows.extend(self.status_rows());
        let mut day = None;
        for (at, mail) in self.listed().iter().enumerate() {
            let today = self.shelf.days.get(at).copied();
            if day != today {
                day = today;
                rows.extend(today.map(Row::Day));
            }
            rows.push(Row::Mail {
                at,
                key: mail.key.0,
                unread: !mail.seen,
                more: (!mail.preview.is_empty(), !mail.files.is_empty()),
                ticked: picking.then(|| self.nav.picked.contains(&mail.key.0)),
            });
        }
        if self.listed().is_empty() {
            rows.push(Row::Quiet(self.quiet_words()));
        }
        rows.push(Row::End);
        rows
    }

    /// Why there is no mail.
    fn quiet_words(&self) -> SharedString {
        let read = self.shelf.of.as_ref() == Some(&self.nav.listing());
        let words = if self.book.broken().is_some() || self.shelf.failed {
            strings::DATABASE_UNREADABLE
        } else if self.book.accounts().is_empty() {
            strings::PHONE_NO_ADDRESS
        } else if read {
            strings::PHONE_EMPTY
        } else {
            strings::PHONE_LOADING
        };
        words.get().into()
    }

    /// Tells the list which rows changed, and only those, so that it stays where it is.
    pub(super) fn take_rows(&mut self, rows: Vec<Row>) {
        let old = &self.rows;
        let same_start = old.iter().zip(&rows).take_while(|(a, b)| a == b).count();
        let left = old.len().min(rows.len()) - same_start;
        let same_end = old
            .iter()
            .rev()
            .zip(rows.iter().rev())
            .take(left)
            .take_while(|(a, b)| a == b)
            .count();
        if same_start != rows.len() || old.len() != rows.len() {
            let changed = same_start..old.len() - same_end;
            self.list
                .splice(changed, rows.len() - same_start - same_end);
        }
        self.rows = rows;
    }
}
