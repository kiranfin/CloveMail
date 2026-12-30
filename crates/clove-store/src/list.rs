//! The bundled inbox as the list shows it: only what a row needs, so that tens of thousands
//! of mails are read quickly and take little memory.

use std::fmt;

use clove_core::{
    mail::{AccountId, FolderId, FolderRole, Mailbox, MessageKey},
    spam::Verdict,
};
use rusqlite::Row;

use crate::{
    MailStore, Result,
    rows::{role_number, split},
};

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
    /// It has a star.
    pub flagged: bool,
    /// The spam filter or the user thinks it is spam.
    pub spam: bool,
    /// Who it went to, only for the sent folder, whose sender is always the user.
    pub to: Vec<Mailbox>,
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
        flagged: row.get("flagged")?,
        spam: row
            .get::<_, Option<f64>>("spam_score")?
            .is_some_and(|score| Verdict::of(score) != Verdict::Good),
        to: Vec::new(),
    })
}

impl MailStore {
    /// The inboxes of all accounts together, the newest first, without the mails that are
    /// put aside at `now`, in seconds since 1970.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn inbox(&self, now: i64) -> Result<Vec<ListedMail>> {
        let mut query = self.db.prepare(
            "SELECT messages.id, folders.account, sender_name, sender_address, subject,
                    received, seen, flagged, spam_score
             FROM messages JOIN folders ON folders.id = messages.folder
             WHERE folders.role = ?1 AND (snoozed_until IS NULL OR snoozed_until <= ?2)
             ORDER BY received DESC, messages.id DESC",
        )?;
        let inbox = i64::from(role_number(FolderRole::Inbox));
        let found = query.query_map([inbox, now], listed)?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// The mails of one folder, the newest first.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn folder_mails(&self, folder: FolderId) -> Result<Vec<ListedMail>> {
        let mut query = self.db.prepare(
            "SELECT messages.id, folders.account, sender_name, sender_address, subject,
                    received, seen, iif(folders.role = ?2, recipients, ''), flagged,
                    spam_score
             FROM messages JOIN folders ON folders.id = messages.folder
             WHERE folders.id = ?1
             ORDER BY received DESC, messages.id DESC",
        )?;
        let sent = role_number(FolderRole::Sent);
        let found = query.query_map([folder.0, i64::from(sent)], |row| {
            let recipients: String = row.get(7)?;
            Ok(ListedMail {
                to: split(&recipients),
                ..listed(row)?
            })
        })?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// How many mails of each folder are unread. Folders without any are left out.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn folder_unread(&self) -> Result<Vec<(FolderId, usize)>> {
        let mut query = self
            .db
            .prepare("SELECT folder, count(*) FROM messages WHERE NOT seen GROUP BY folder")?;
        let found = query.query_map([], |row| {
            let count: i64 = row.get(1)?;
            Ok((
                FolderId(row.get(0)?),
                usize::try_from(count).unwrap_or_default(),
            ))
        })?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Scratch, envelope, inbox, save};

    #[test]
    fn a_folder_lists_its_own_mails_and_the_sent_one_says_to_whom() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, inbox) = inbox(&mut store);
        let sent = store.folder(account, FolderRole::Sent, "Sent").unwrap().id;
        let mut out = envelope(2, "out");
        out.envelope.to = vec![Mailbox::new("Anna", "anna@example.org")];
        save(&mut store, inbox, &envelope(1, "in"));
        save(&mut store, sent, &out);

        let found = store.folder_mails(sent).unwrap();

        assert_eq!(found.len(), 1);
        assert_eq!(found[0].to[0].shown_as(), "Anna");
        assert_eq!(store.folder_mails(inbox).unwrap()[0].to, []);
        let mut unread = store.folder_unread().unwrap();
        unread.sort_by_key(|(folder, _)| folder.0);
        assert_eq!(unread, [(inbox, 1), (sent, 1)]);
    }
}
