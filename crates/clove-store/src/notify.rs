//! The mails Windows may be told about: new ones in an inbox and returned ones.

use clove_core::mail::{AccountId, FolderRole, Mailbox, MessageKey};
use rusqlite::{Row, Transaction, TransactionBehavior, params};

use crate::{MailStore, Result, rows::role_number};

/// A mail that is new in an inbox, or came back to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fresh {
    /// Which mail.
    pub key: MessageKey,
    /// Of which address.
    pub account: AccountId,
    /// That address.
    pub address: String,
    /// The sender.
    pub from: Mailbox,
    /// The subject, empty if there is none.
    pub subject: String,
    /// When it came or came back, in seconds since 1970.
    pub at: i64,
    /// Whether it counts as important; one that was put aside does.
    pub important: bool,
}

/// What still waits to be looked at. A new mail waits until the rules and the importance are
/// through with it, one that was put aside until its time.
///
/// The `+` keeps SQLite from going through every judged mail instead of the few that wait.
const READY: &str = "messages.notify AND NOT messages.rules_pending AND +messages.judged > 0
    AND (messages.snoozed_until IS NULL OR messages.snoozed_until <= ?1)";

/// Whether nothing was done with a mail yet and it still lies in an inbox.
const OPEN: &str = "folders.role = ?2 AND NOT messages.seen AND NOT messages.done
    AND NOT messages.answered";

fn fresh(row: &Row) -> rusqlite::Result<Fresh> {
    let text = |column| row.get::<_, String>(column);
    let back: Option<i64> = row.get("snoozed_until")?;
    let received: i64 = row.get("received")?;
    Ok(Fresh {
        key: MessageKey(row.get("id")?),
        account: AccountId(row.get("account")?),
        address: row.get("address")?,
        from: Mailbox::new(&text("sender_name")?, &text("sender_address")?),
        subject: row.get("subject")?,
        at: back.map_or(received, |back| back.max(received)),
        important: back.is_some() || row.get("important")?,
    })
}

impl MailStore {
    /// The mails that are ready at `now` to be told of, the oldest first. Each is returned
    /// only once, also if it is not shown in the end.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn take_fresh(&mut self, now: i64) -> Result<Vec<Fresh>> {
        // A look without the lock first, since mostly nothing waits.
        let waiting = format!("SELECT 1 FROM messages WHERE {READY}");
        if !self.db.prepare_cached(&waiting)?.exists([now])? {
            return Ok(Vec::new());
        }
        let change = Transaction::new_unchecked(&self.db, TransactionBehavior::Immediate)?;
        let sql = format!(
            "SELECT messages.*, folders.account, accounts.address
             FROM messages JOIN folders ON folders.id = messages.folder
             JOIN accounts ON accounts.id = folders.account
             WHERE {READY} AND {OPEN}
                 AND instr(',' || messages.reasons || ',', ',spam,') = 0
             ORDER BY messages.received, messages.id"
        );
        let wanted = params![now, role_number(FolderRole::Inbox)];
        let mut query = change.prepare(&sql)?;
        let found = query.query_map(wanted, fresh)?;
        let found = found.collect::<rusqlite::Result<Vec<_>>>()?;
        drop(query);
        change.execute(
            &format!("UPDATE messages SET notify = 0 WHERE {READY}"),
            [now],
        )?;
        change.commit()?;
        Ok(found)
    }

    /// Those of `keys` that are still unread in an inbox at `now` and were not put aside.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn still_news(&self, keys: &[MessageKey], now: i64) -> Result<Vec<MessageKey>> {
        let sql = format!(
            "SELECT 1 FROM messages JOIN folders ON folders.id = messages.folder
             WHERE messages.id = ?3 AND {OPEN}
                 AND (messages.snoozed_until IS NULL OR messages.snoozed_until <= ?1)"
        );
        let mut query = self.db.prepare(&sql)?;
        let inbox = role_number(FolderRole::Inbox);
        let mut open = Vec::new();
        for &key in keys {
            if query.exists(params![now, inbox, key.0])? {
                open.push(key);
            }
        }
        Ok(open)
    }
}

#[cfg(test)]
#[path = "notify_tests.rs"]
mod tests;
