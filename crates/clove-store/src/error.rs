//! What can go wrong with the database. No message holds anything out of a mail.

use std::{io, result};

use rusqlite::ErrorCode;
use thiserror::Error;

/// The result of a database call.
pub type Result<T> = result::Result<T, StoreError>;

/// Why the database could not do something.
#[derive(Debug, Error)]
pub enum StoreError {
    /// A newer Clove Mail wrote it.
    #[error("the database is from a newer version")]
    Newer,
    /// Not a database, or parts of it are unreadable.
    #[error("the database is damaged")]
    Damaged,
    /// The copy before an upgrade could not be made.
    #[error("the database could not be copied")]
    Copy(#[source] io::Error),
    /// A file of a draft could not be written or read.
    #[error("a file of a draft could not be used")]
    File(#[source] io::Error),
    /// An older database could not be brought up to date. It is as it was.
    #[error("the database could not be upgraded")]
    Upgrade(#[source] rusqlite::Error),
    /// There is no room to write. What is stored can still be read.
    #[error("the disk is full")]
    Full,
    /// Anything else SQLite reports.
    #[error("the database failed")]
    Sqlite(#[source] rusqlite::Error),
}

impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self {
        match error.sqlite_error_code() {
            Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => Self::Damaged,
            Some(ErrorCode::DiskFull) => Self::Full,
            _ => Self::Sqlite(error),
        }
    }
}

impl StoreError {
    /// Whether it failed for lack of room, in the database or beside it.
    #[must_use]
    pub fn disk_full(&self) -> bool {
        match self {
            Self::Full => true,
            Self::Copy(error) | Self::File(error) => error.kind() == io::ErrorKind::StorageFull,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use clove_core::compose::Draft;

    use crate::testing::{Scratch, count, inbox};

    #[test]
    fn a_full_disk_is_named_and_what_is_stored_can_still_be_read() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, _) = inbox(&mut store);
        // SQLite answers like on a full disk once it may not grow.
        let pages: i64 = store
            .db
            .query_row("PRAGMA page_count", [], |row| row.get(0))
            .unwrap();
        let limit = format!("PRAGMA max_page_count = {pages};");
        store.db.execute_batch(&limit).unwrap();
        let mut draft = Draft::new(account, "jo@example.org".to_owned());
        draft.text = "lang ".repeat(100_000);

        let refused = store.save_draft(None, &draft, 1);

        assert!(refused.is_err_and(|error| error.disk_full()));
        assert_eq!(store.accounts().unwrap().len(), 1);
        assert_eq!(count(&store, "drafts"), 0, "nothing half written");
    }
}
