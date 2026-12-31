//! Mails that were put aside until later.

use clove_core::mail::{AccountId, FolderRole, Mailbox, MessageKey};
use rusqlite::{OptionalExtension as _, params};

use crate::{MailStore, Result, rows::role_number};

/// How long a mail is put aside, in seconds since 1970.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Snooze {
    /// When it comes back.
    pub until: i64,
    /// When it was put aside; an answer that came later brings it back at once.
    pub at: i64,
}

/// A mail that waits for its time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snoozed {
    /// Which mail.
    pub key: MessageKey,
    /// Of which address.
    pub account: AccountId,
    /// The sender.
    pub from: Mailbox,
    /// The subject, empty if there is none.
    pub subject: String,
    /// When it comes back.
    pub until: i64,
}

impl MailStore {
    /// Puts a mail aside or, with `None`, forgets that it ever was. Returns what it was
    /// before, so that this can be taken back.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn set_snooze(&mut self, key: MessageKey, to: Option<Snooze>) -> Result<Option<Snooze>> {
        let change = self.db.transaction()?;
        let before = change
            .query_row(
                "SELECT snoozed_until, snoozed_at FROM messages
                 WHERE id = ?1 AND snoozed_until IS NOT NULL",
                [key.0],
                |row| {
                    Ok(Snooze {
                        until: row.get(0)?,
                        at: row.get(1)?,
                    })
                },
            )
            .optional()?;
        change.execute(
            "UPDATE messages SET snoozed_until = ?2, snoozed_at = ?3 WHERE id = ?1",
            params![key.0, to.map(|to| to.until), to.map(|to| to.at)],
        )?;
        change.commit()?;
        Ok(before)
    }

    /// The mails of all inboxes that still wait at `now`, the one that comes back first
    /// at the top.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn snoozed(&self, now: i64) -> Result<Vec<Snoozed>> {
        let mut query = self.db.prepare_cached(
            "SELECT messages.id, folders.account, sender_name, sender_address, subject,
                    snoozed_until
             FROM messages JOIN folders ON folders.id = messages.folder
             WHERE folders.role = ?1 AND snoozed_until > ?2
             ORDER BY snoozed_until, messages.id",
        )?;
        let inbox = role_number(FolderRole::Inbox);
        let found = query.query_map(params![inbox, now], |row| {
            let (name, address): (String, String) = (row.get(2)?, row.get(3)?);
            Ok(Snoozed {
                key: MessageKey(row.get(0)?),
                account: AccountId(row.get(1)?),
                from: Mailbox::new(&name, &address),
                subject: row.get(4)?,
                until: row.get(5)?,
            })
        })?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }
}

#[cfg(test)]
#[path = "snooze_tests.rs"]
mod tests;
