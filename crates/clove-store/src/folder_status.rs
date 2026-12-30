//! What the server last said about a folder, so that only those that changed are read
//! again.

use clove_core::mail::FolderId;
use rusqlite::{OptionalExtension as _, params};

use crate::{MailStore, Result};

/// A folder as the server describes it without opening it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FolderStatus {
    /// How many mails it has.
    pub total: u32,
    /// How many of them are unread.
    pub unread: u32,
    /// The number the next mail gets.
    pub uidnext: u32,
    /// The mark of its numbering.
    pub uidvalidity: u32,
    /// The mark of its last change, zero where the server keeps none.
    pub modseq: u64,
}

impl MailStore {
    /// What the server said when the folder was last read, `None` before that.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn folder_status(&self, folder: FolderId) -> Result<Option<FolderStatus>> {
        let found = self.db.query_row(
            "SELECT total, unread, uidnext, uidvalidity, status_modseq FROM folders
             WHERE id = ?1 AND total IS NOT NULL",
            [folder.0],
            |row| {
                Ok(FolderStatus {
                    total: row.get(0)?,
                    unread: row.get(1)?,
                    uidnext: row.get(2)?,
                    uidvalidity: row.get(3)?,
                    modseq: row.get::<_, i64>(4)?.cast_unsigned(),
                })
            },
        );
        Ok(found.optional()?)
    }

    /// Notes what the server said about a folder that was just read.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn set_folder_status(&mut self, folder: FolderId, status: FolderStatus) -> Result<()> {
        self.db.execute(
            "UPDATE folders SET total = ?2, unread = ?3, uidnext = ?4, status_modseq = ?5
             WHERE id = ?1",
            params![
                folder.0,
                status.total,
                status.unread,
                status.uidnext,
                status.modseq.cast_signed(),
            ],
        )?;
        Ok(())
    }

    /// The server's mark of the last change the local flags have seen, zero for none.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn modseq(&self, folder: FolderId) -> Result<u64> {
        let found = self.db.query_row(
            "SELECT modseq FROM folders WHERE id = ?1",
            [folder.0],
            |row| row.get::<_, i64>(0),
        );
        Ok(found.optional()?.unwrap_or(0).cast_unsigned())
    }

    /// Notes up to which change the local flags are.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn set_modseq(&mut self, folder: FolderId, modseq: u64) -> Result<()> {
        self.db.execute(
            "UPDATE folders SET modseq = ?2 WHERE id = ?1",
            params![folder.0, modseq.cast_signed()],
        )?;
        Ok(())
    }
}
