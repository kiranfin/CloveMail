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
    /// Anything else SQLite reports, such as a full disk.
    #[error("the database failed")]
    Sqlite(#[source] rusqlite::Error),
}

impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self {
        match error.sqlite_error_code() {
            Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => Self::Damaged,
            _ => Self::Sqlite(error),
        }
    }
}
