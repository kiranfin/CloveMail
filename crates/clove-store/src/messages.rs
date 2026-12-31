//! The mails: what the sync puts in and what the list shows.

use clove_core::mail::{
    AccountId, Envelope, Flags, FolderId, FolderRole, Mailbox, Message, MessageKey,
};
use rusqlite::{Connection, OptionalExtension as _, Row, params};

use crate::{
    MailStore, Result,
    actions::waiting,
    contacts,
    index::reindex,
    moves,
    rows::{checks_number, checks_of, joined, role_number, split},
    rules,
};

/// A mail as the sync found it on the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewMessage {
    /// The server's number for it.
    pub uid: u32,
    /// What it says about itself.
    pub envelope: Envelope,
    /// What happened to it.
    pub flags: Flags,
    /// Its first words, if they are known already.
    pub preview: String,
}

fn message(row: &Row) -> rusqlite::Result<Message> {
    let text = |column| row.get::<_, String>(column);
    let sender = Mailbox::new(&text("sender_name")?, &text("sender_address")?);
    Ok(Message {
        key: MessageKey(row.get("id")?),
        account: AccountId(row.get("account")?),
        folder: FolderId(row.get("folder")?),
        uid: row.get("number")?,
        envelope: Envelope {
            message_id: row.get("message_id")?,
            in_reply_to: row.get("in_reply_to")?,
            from: sender,
            to: split(&text("recipients")?),
            cc: split(&text("copies")?),
            subject: row.get("subject")?,
            list: row.get("list_id")?,
            checks: checks_of(row.get("checks")?),
            bulk: row.get("bulk")?,
            urgent: row.get("urgent")?,
            received: row.get("received")?,
            size: row.get("size")?,
        },
        flags: Flags {
            seen: row.get("seen")?,
            flagged: row.get("flagged")?,
            answered: row.get("answered")?,
        },
        preview: row.get("preview")?,
        has_attachments: row.get("has_attachments")?,
    })
}

const SELECT: &str = "
SELECT messages.*, folders.account, max(messages.uid, 0) AS number,
       EXISTS (SELECT 1 FROM attachments WHERE message = messages.id) AS has_attachments
FROM messages JOIN folders ON folders.id = messages.folder";

fn insert(db: &Connection, folder: FolderId, new: &NewMessage) -> Result<MessageKey> {
    let e = &new.envelope;
    // A preview that is already there is not emptied by a sync of the headers.
    let mut statement = db.prepare_cached(
        "INSERT INTO messages (folder, uid, message_id, in_reply_to, sender_name,
             sender_address, recipients, copies, subject, received, size, seen, flagged,
             answered, preview, list_id, checks, bulk, urgent)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)
         ON CONFLICT (folder, uid) DO UPDATE SET
             seen = excluded.seen, flagged = excluded.flagged, answered = excluded.answered,
             preview = iif(excluded.preview = '', preview, excluded.preview)
         RETURNING id",
    )?;
    let key = statement.query_row(
        params![
            folder.0,
            new.uid,
            e.message_id,
            e.in_reply_to,
            e.from.name(),
            e.from.address(),
            joined(&e.to),
            joined(&e.cc),
            e.subject,
            e.received,
            e.size,
            new.flags.seen,
            new.flags.flagged,
            new.flags.answered,
            new.preview,
            e.list,
            checks_number(e.checks),
            e.bulk,
            e.urgent,
        ],
        |row| row.get(0),
    )?;
    Ok(MessageKey(key))
}

fn save(db: &Connection, folder: FolderId, new: &NewMessage) -> Result<Option<MessageKey>> {
    let mut new = new.clone();
    for action in waiting(db, folder, new.uid)? {
        if action.moves() {
            return Ok(None);
        }
        new.flags = action.flags_after(new.flags);
    }
    moves::adopt(db, folder, new.uid, new.envelope.message_id.as_deref())?;
    let known = db
        .prepare_cached("SELECT 1 FROM messages WHERE folder = ?1 AND uid = ?2")?
        .exists(params![folder.0, new.uid])?;
    let key = insert(db, folder, &new)?;
    if !known {
        contacts::note(db, folder, &new.envelope)?;
        rules::await_rules(db, folder, key, new.uid)?;
    }
    reindex(db, key)?;
    Ok(Some(key))
}

impl MailStore {
    /// Saves a batch of mails of the server, updating those with a known number. A mail that
    /// the user moved away and the server does not know about yet stays away, and a read mark
    /// that is still waiting wins over the server's. Writing many at once is what makes a
    /// first sync quick.
    ///
    /// Returns a key for each mail, or `None` for one that stays away.
    ///
    /// # Errors
    ///
    /// If the database fails. Nothing of the batch is saved then.
    pub fn save_messages(
        &mut self,
        folder: FolderId,
        batch: &[NewMessage],
    ) -> Result<Vec<Option<MessageKey>>> {
        let change = self.db.transaction()?;
        let keys = batch.iter().map(|new| save(&change, folder, new));
        let keys = keys.collect::<Result<_>>()?;
        change.commit()?;
        Ok(keys)
    }

    /// Takes over what the server says happened to known mails. A read mark that is still
    /// waiting to reach the server wins.
    ///
    /// # Errors
    ///
    /// If the database fails. Nothing is changed then.
    pub fn set_flags(&mut self, folder: FolderId, flags: &[(u32, Flags)]) -> Result<()> {
        let change = self.db.transaction()?;
        for &(uid, mut flags) in flags {
            for action in waiting(&change, folder, uid)? {
                flags = action.flags_after(flags);
            }
            change
                .prepare_cached(
                    "UPDATE messages SET seen = ?3, flagged = ?4, answered = ?5
                     WHERE folder = ?1 AND uid = ?2",
                )?
                .execute(params![
                    folder.0,
                    uid,
                    flags.seen,
                    flags.flagged,
                    flags.answered
                ])?;
        }
        change.commit()?;
        Ok(())
    }

    /// Forgets mails the server does not have any more.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn remove_messages(&mut self, folder: FolderId, uids: &[u32]) -> Result<()> {
        let change = self.db.transaction()?;
        for uid in uids {
            change.execute(
                "DELETE FROM messages WHERE folder = ?1 AND uid = ?2",
                params![folder.0, uid],
            )?;
        }
        change.commit()?;
        Ok(())
    }

    /// The server numbers of the mails of a folder, rising.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn uids(&self, folder: FolderId) -> Result<Vec<u32>> {
        let mut query = self
            .db
            .prepare("SELECT uid FROM messages WHERE folder = ?1 AND uid > 0 ORDER BY uid")?;
        let found = query.query_map([folder.0], |row| row.get(0))?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// Every mail of a folder as a whole, the newest first, for rules that are tried out.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn whole_folder(&self, folder: FolderId) -> Result<Vec<Message>> {
        let sql =
            format!("{SELECT} WHERE messages.folder = ?1 ORDER BY received DESC, messages.id DESC");
        let mut query = self.db.prepare(&sql)?;
        let found = query.query_map([folder.0], message)?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// One mail, if it is still there.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn message(&self, key: MessageKey) -> Result<Option<Message>> {
        let sql = format!("{SELECT} WHERE messages.id = ?1");
        Ok(self.db.query_row(&sql, [key.0], message).optional()?)
    }

    /// How many mails of each inbox are unread. Accounts without any are left out.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn unread(&self, now: i64) -> Result<Vec<(AccountId, usize)>> {
        let mut query = self.db.prepare(
            "SELECT folders.account, count(*) FROM messages
             JOIN folders ON folders.id = messages.folder
             WHERE folders.role = ?1 AND NOT seen
                 AND (snoozed_until IS NULL OR snoozed_until <= ?2)
             GROUP BY folders.account",
        )?;
        let inbox = i64::from(role_number(FolderRole::Inbox));
        let found = query.query_map([inbox, now], |row| {
            let count: i64 = row.get(1)?;
            Ok((
                AccountId(row.get(0)?),
                usize::try_from(count).unwrap_or_default(),
            ))
        })?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }
}

#[cfg(test)]
#[path = "messages_tests.rs"]
mod tests;
