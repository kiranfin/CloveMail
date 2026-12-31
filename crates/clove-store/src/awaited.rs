//! Own mails for which the user waits for an answer.

use clove_core::mail::{AccountId, FolderId, FolderRole, Mailbox, MessageKey};
use rusqlite::{OptionalExtension as _, params};

use crate::{
    MailStore, Result,
    rows::{role_number, split},
};

/// A sent mail that no answer came to yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Awaited {
    /// Which mail.
    pub key: MessageKey,
    /// Of which address.
    pub account: AccountId,
    /// The folder it lies in.
    pub folder: FolderId,
    /// Whom it went to first, if the mail says.
    pub to: Option<Mailbox>,
    /// The subject, empty if there is none.
    pub subject: String,
    /// When it was sent, in seconds since 1970.
    pub sent: i64,
}

impl MailStore {
    /// Whether an answer to a mail is waited for. `None` if it is not a sent mail that
    /// answers could be told by.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn awaits(&self, key: MessageKey) -> Result<Option<bool>> {
        let mut query = self.db.prepare_cached(
            "SELECT EXISTS (SELECT 1 FROM awaited WHERE awaited.message_id = messages.message_id)
             FROM messages JOIN folders ON folders.id = messages.folder
             WHERE messages.id = ?1 AND folders.role = ?2 AND messages.message_id <> ''",
        )?;
        let wanted = params![key.0, role_number(FolderRole::Sent)];
        Ok(query.query_row(wanted, |row| row.get(0)).optional()?)
    }

    /// Starts or ends the waiting for an answer to a sent mail. Nothing happens to others.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn set_awaited(&mut self, key: MessageKey, waits: bool) -> Result<()> {
        if self.awaits(key)?.is_none() {
            return Ok(());
        }
        let sql = if waits {
            "INSERT OR IGNORE INTO awaited (message_id)
             SELECT message_id FROM messages WHERE id = ?1"
        } else {
            "DELETE FROM awaited
             WHERE message_id = (SELECT message_id FROM messages WHERE id = ?1)"
        };
        self.db.execute(sql, [key.0])?;
        Ok(())
    }

    /// The sent mails that still wait for an answer, the longest first.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn awaited(&self) -> Result<Vec<Awaited>> {
        // An answer that was stored before the mark was set did not end it.
        let mut query = self.db.prepare_cached(
            "SELECT messages.id, folders.account, messages.folder, recipients, subject, received
             FROM awaited
             JOIN messages ON messages.message_id = awaited.message_id
             JOIN folders ON folders.id = messages.folder
             WHERE folders.role = ?1 AND NOT EXISTS (
                 SELECT 1 FROM messages AS reply JOIN folders AS at ON at.id = reply.folder
                 WHERE reply.in_reply_to = awaited.message_id
                     AND coalesce(at.role, -1) NOT IN (?1, ?2))
             GROUP BY awaited.message_id
             ORDER BY received, messages.id",
        )?;
        let roles = params![
            role_number(FolderRole::Sent),
            role_number(FolderRole::Drafts)
        ];
        let found = query.query_map(roles, |row| {
            Ok(Awaited {
                key: MessageKey(row.get(0)?),
                account: AccountId(row.get(1)?),
                folder: FolderId(row.get(2)?),
                to: split(&row.get::<_, String>(3)?).into_iter().next(),
                subject: row.get(4)?,
                sent: row.get(5)?,
            })
        })?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }
}

#[cfg(test)]
#[path = "awaited_tests.rs"]
mod tests;
