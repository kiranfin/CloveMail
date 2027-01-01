//! The local mail database: accounts, folders, mails and what still has to reach a server.
//! Every part of the program that needs it opens its own [`MailStore`] on the same file.

mod accounts;
mod actions;
mod awaited;
mod bodies;
mod contacts;
mod deadlines;
mod draft_files;
mod drafts;
mod emptying;
mod error;
mod filing;
mod folder_look;
mod folder_status;
mod folder_uses;
mod folders;
mod glance;
mod importance;
mod index;
mod leaving;
mod list;
mod messages;
mod moves;
mod notify;
mod outbox;
mod rebuild;
mod rows;
mod rule_edit;
mod rules;
mod saved_drafts;
mod schema;
#[cfg(test)]
mod schema_upgrade_tests;
mod search;
mod send_settings;
mod senders;
mod server_drafts;
mod snooze;
mod spam;
mod spam_use;

#[cfg(test)]
mod testing;
mod today;

use std::{path::Path, time::Duration};

use rusqlite::{Connection, TransactionBehavior};

pub use actions::{Applied, PendingAction};
pub use awaited::Awaited;
pub use emptying::Emptying;
pub use error::{Result, StoreError};
pub use filing::{ServerDraft, Unsettled};
pub use folder_status::FolderStatus;
pub use folders::{Folder, ListedFolder};
pub use leaving::LeavingMail;
pub use list::ListedMail;
pub use messages::NewMessage;
pub use notify::Fresh;
pub use outbox::{OutboxMail, WaitingMail};
pub use rebuild::{ask_rebuild, is_damaged, rebuild_if_asked};
pub use rules::{Logged, Waiting};
pub use saved_drafts::{Discarded, SavedDraft};
pub use search::{Found, FoundMail};
pub use server_drafts::ListedDraft;
pub use snooze::{Snooze, Snoozed};
pub use today::{LoginLine, Task, Today, Waiting as KindWaiting};

/// One connection to the database.
pub struct MailStore {
    db: Connection,
}

impl MailStore {
    /// Opens the database, creating or upgrading it as needed.
    ///
    /// # Errors
    ///
    /// If the file is damaged, was written by a newer Clove Mail or cannot be used. It is not
    /// changed then.
    pub fn open(path: &Path) -> Result<Self> {
        Self::open_as(path, schema::MIGRATIONS)
    }

    fn open_as(path: &Path, migrations: &[&str]) -> Result<Self> {
        let mut db = Connection::open(path)?;
        db.busy_timeout(Duration::from_secs(10))?;
        // Several connections write. One that only asks for the lock after reading fails at
        // once instead of waiting.
        db.set_transaction_behavior(TransactionBehavior::Immediate);
        // First only a look, so that a file that is refused stays as it is.
        let version = schema::version(&db)?;
        schema::refuse_newer(version, migrations)?;
        db.execute_batch(
            "PRAGMA journal_mode = WAL;
             -- Off only until the tables are up to date.
             PRAGMA foreign_keys = OFF;
             PRAGMA secure_delete = ON;
             -- With a write ahead log a power cut can lose the last changes, but not damage
             -- the file. Waiting for the disk after every change is far slower.
             PRAGMA synchronous = NORMAL;",
        )?;
        schema::upgrade(&mut db, path, version, migrations)?;
        db.execute_batch("PRAGMA foreign_keys = ON;")?;
        Ok(Self { db })
    }
}
