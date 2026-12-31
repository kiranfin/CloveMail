//! The mails a rule moved to the trash with a deadline. Every doubt drops the deadline, since
//! what it deletes is gone for good.

use clove_core::mail::{AccountId, FolderId, MessageKey};
use rusqlite::{Connection, OptionalExtension as _, params};

use crate::{MailStore, Result};

const DAY: i64 = 24 * 60 * 60;

/// How long a deadline that has passed waits for its mail to show up again.
const WAITED: i64 = 30 * DAY;

/// Which mail a deadline is for.
pub(crate) type Named = Option<(i64, String, i64)>;

/// Whether the mail of a deadline is in a folder that is the trash, or in one that is not.
macro_rules! mail_is {
    ($trash:literal) => {
        concat!(
            "EXISTS (SELECT 1 FROM messages JOIN folders ON folders.id = messages.folder
                 WHERE messages.message_id = d.message_id AND messages.received = d.received
                     AND folders.account = d.account AND folders.id ",
            $trash,
            " ?2)"
        )
    };
}

/// How the deadline of a mail is found, `None` for a mail without a `Message-ID`: it could
/// not be told apart after a move, so it never gets one.
pub(crate) fn of(db: &Connection, key: MessageKey) -> Result<Named> {
    let found = db
        .query_row(
            "SELECT folders.account, message_id, received
             FROM messages JOIN folders ON folders.id = messages.folder
             WHERE messages.id = ?1 AND message_id <> ''",
            [key.0],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    Ok(found)
}

/// Gives a mail that is about to go to the trash `days` from `now`.
pub(crate) fn set(db: &Connection, key: MessageKey, days: u16, now: i64) -> Result<()> {
    if let Some((account, message_id, received)) = of(db, key)? {
        db.execute(
            "INSERT OR REPLACE INTO trash_deadlines (account, message_id, received, due)
             VALUES (?1, ?2, ?3, ?4)",
            params![account, message_id, received, now + i64::from(days) * DAY],
        )?;
    }
    Ok(())
}

pub(crate) fn forget(db: &Connection, named: Named) -> Result<()> {
    if let Some((account, message_id, received)) = named {
        db.execute(
            "DELETE FROM trash_deadlines
             WHERE account = ?1 AND message_id = ?2 AND received = ?3",
            params![account, message_id, received],
        )?;
    }
    Ok(())
}

impl MailStore {
    /// Drops the deadlines of mails that are not in the trash any more, moved here or on
    /// another device, and those whose mail has not shown up long after they passed.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn settle_deadlines(&mut self, account: AccountId, now: i64) -> Result<()> {
        let trash = self.trash(account)?.map_or(0, |folder| folder.0);
        self.db.execute(
            concat!(
                "DELETE FROM trash_deadlines AS d WHERE account = ?1 AND NOT ",
                mail_is!("="),
                " AND (due < ?3 OR ",
                mail_is!("<>"),
                ")"
            ),
            params![account.0, trash, now - WAITED],
        )?;
        Ok(())
    }

    /// The server numbers of the mails in the trash whose deadline has passed at `now`.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn expired(&self, account: AccountId, now: i64) -> Result<Vec<u32>> {
        let Some(trash) = self.trash(account)? else {
            return Ok(Vec::new());
        };
        let mut query = self.db.prepare(
            "SELECT uid FROM trash_deadlines AS d JOIN messages USING (message_id, received)
             WHERE d.account = ?1 AND messages.folder = ?2 AND uid > 0 AND due <= ?3
             ORDER BY uid",
        )?;
        let found = query.query_map(params![account.0, trash.0, now], |row| row.get(0))?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// Removes mails that were deleted for good, with their deadlines.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn remove_expired(&mut self, trash: FolderId, uids: &[u32]) -> Result<()> {
        let change = self.db.transaction()?;
        for uid in uids {
            let key = change
                .query_row(
                    "SELECT id FROM messages WHERE folder = ?1 AND uid = ?2",
                    params![trash.0, uid],
                    |row| row.get(0).map(MessageKey),
                )
                .optional()?;
            if let Some(key) = key {
                let named = of(&change, key)?;
                forget(&change, named)?;
                change.execute("DELETE FROM messages WHERE id = ?1", [key.0])?;
            }
        }
        change.commit()?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "deadlines_tests.rs"]
mod tests;
