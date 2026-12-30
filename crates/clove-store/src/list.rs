//! The bundled inbox as the list shows it: only what a row needs, so that tens of thousands
//! of mails are read quickly and take little memory.

use std::fmt;

use clove_core::mail::{AccountId, FolderRole, Mailbox, MessageKey};
use rusqlite::Row;

use crate::{MailStore, Result, rows::role_number};

/// One row of the inbox.
#[derive(Clone, PartialEq, Eq)]
pub struct ListedMail {
    /// Which mail.
    pub key: MessageKey,
    /// Of which address.
    pub account: AccountId,
    /// The sender.
    pub from: Mailbox,
    /// The subject, empty if there is none.
    pub subject: String,
    /// When the server received it, in seconds since 1970.
    pub received: i64,
    /// It was read.
    pub seen: bool,
}

impl fmt::Debug for ListedMail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ListedMail")
            .field("key", &self.key)
            .field("account", &self.account)
            .finish_non_exhaustive()
    }
}

pub(crate) fn listed(row: &Row) -> rusqlite::Result<ListedMail> {
    let name: String = row.get(2)?;
    let address: String = row.get(3)?;
    Ok(ListedMail {
        key: MessageKey(row.get(0)?),
        account: AccountId(row.get(1)?),
        from: Mailbox::new(&name, &address),
        subject: row.get(4)?,
        received: row.get(5)?,
        seen: row.get(6)?,
    })
}

impl MailStore {
    /// The inboxes of all accounts together, the newest first.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn inbox(&self) -> Result<Vec<ListedMail>> {
        let mut query = self.db.prepare(
            "SELECT messages.id, folders.account, sender_name, sender_address, subject,
                    received, seen
             FROM messages JOIN folders ON folders.id = messages.folder
             WHERE folders.role = ?1
             ORDER BY received DESC, messages.id DESC",
        )?;
        let found = query.query_map([role_number(FolderRole::Inbox)], listed)?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }
}
