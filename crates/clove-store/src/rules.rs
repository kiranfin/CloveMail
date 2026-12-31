//! The rules of each address, which mails still wait for them and what they did.

use clove_core::{
    mail::{AccountId, Action, FolderId, FolderRole, MessageKey},
    rules::{Rule, RuleDefinition, RuleId},
};
use rusqlite::{Connection, Row, params};

use crate::{
    Applied, MailStore, Result, StoreError,
    actions::perform,
    deadlines,
    rows::{action_number, action_of, role_number, unreadable},
};

/// How long the log is kept, in seconds.
const KEPT: i64 = 30 * 24 * 60 * 60;

/// A new mail of an inbox that the rules have not looked at yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Waiting {
    /// Which mail.
    pub key: MessageKey,
    /// Its number on the server.
    pub uid: u32,
}

/// Something a rule did with a mail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Logged {
    /// Which rule.
    pub rule: RuleId,
    /// Which mail.
    pub message: MessageKey,
    /// What it did.
    pub action: Action,
    /// When, in seconds since 1970.
    pub at: i64,
}

/// Notes that a mail that was not saved before is new, if it arrived in an inbox that was
/// read before.
pub(crate) fn await_rules(
    db: &Connection,
    folder: FolderId,
    key: MessageKey,
    uid: u32,
) -> Result<()> {
    db.prepare_cached(
        "UPDATE messages SET rules_pending = 1, notify = 1 WHERE id = ?1 AND EXISTS
             (SELECT 1 FROM folders WHERE id = ?2 AND role = ?3 AND rules_after < ?4)",
    )?
    .execute(params![
        key.0,
        folder.0,
        role_number(FolderRole::Inbox),
        uid
    ])?;
    Ok(())
}

/// The rules are through with a mail, or are to leave it alone.
pub(crate) fn done(db: &Connection, key: MessageKey) -> Result<()> {
    db.execute(
        "UPDATE messages SET rules_pending = 0 WHERE id = ?1",
        [key.0],
    )?;
    Ok(())
}

fn rule(row: &Row) -> rusqlite::Result<(i64, bool, String)> {
    Ok((row.get(0)?, row.get(1)?, row.get(2)?))
}

/// Whether the rules did something with this very mail before. It came back into the inbox
/// then, moved by hand on another device, and stays there.
fn ran_before(db: &Connection, key: MessageKey) -> Result<bool> {
    let found = db
        .prepare_cached(
            "SELECT 1 FROM rule_log
             JOIN messages ON messages.message_id = rule_log.message_id
                 AND messages.received = rule_log.received
             JOIN folders ON folders.id = messages.folder
             WHERE messages.id = ?1 AND rule_log.account = folders.account",
        )?
        .exists([key.0])?;
    Ok(found)
}

pub(crate) fn log(
    db: &Connection,
    key: MessageKey,
    (rule, action): (RuleId, Action),
    at: i64,
) -> Result<()> {
    let target = match action {
        Action::MoveTo(folder) => Some(folder.0),
        _ => None,
    };
    let days = match action {
        Action::TrashFor(days) => Some(days),
        _ => None,
    };
    db.execute(
        "INSERT INTO rule_log
             (account, rule, message, message_id, received, action, target, at, days)
         SELECT folders.account, ?2, messages.id, message_id, received, ?3, ?4, ?5, ?6
         FROM messages JOIN folders ON folders.id = messages.folder
         WHERE messages.id = ?1",
        params![key.0, rule.0, action_number(action), target, at, days],
    )?;
    if let Some(days) = days {
        deadlines::set(db, key, days, at)?;
    }
    Ok(())
}

impl MailStore {
    /// Adds a rule to an address, behind its others, and switches it on.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn add_rule(&mut self, account: AccountId, rule: &RuleDefinition) -> Result<RuleId> {
        let id = self.db.query_row(
            "INSERT INTO rules (account, position, enabled, definition)
             VALUES (?1,
                 (SELECT coalesce(max(position), 0) + 1 FROM rules WHERE account = ?1), 1, ?2)
             RETURNING id",
            params![account.0, rule.to_json()],
            |row| row.get(0),
        )?;
        Ok(RuleId(id))
    }

    /// The rules of an address, in the order they run.
    ///
    /// # Errors
    ///
    /// If the database fails or holds a rule that cannot be read.
    pub fn rules(&self, account: AccountId) -> Result<Vec<Rule>> {
        let mut query = self.db.prepare(
            "SELECT id, enabled, definition FROM rules WHERE account = ?1
             ORDER BY position, id",
        )?;
        let found = query.query_map([account.0], rule)?;
        found
            .map(|row| {
                let (id, enabled, json) = row?;
                Ok(Rule {
                    id: RuleId(id),
                    account,
                    enabled,
                    definition: RuleDefinition::from_json(&json)
                        .map_err(|_| StoreError::Damaged)?,
                })
            })
            .collect()
    }

    /// The new mails of an inbox the rules have to look at, the oldest first. The first call
    /// for an inbox says that what is there now is not new, so it has to follow a whole look
    /// at it.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn awaiting_rules(&mut self, inbox: FolderId) -> Result<Vec<Waiting>> {
        self.db.execute(
            "UPDATE folders SET rules_after =
                 (SELECT coalesce(max(uid), 0) FROM messages WHERE folder = ?1)
             WHERE id = ?1 AND rules_after IS NULL",
            [inbox.0],
        )?;
        let mut query = self.db.prepare(
            "SELECT id, uid FROM messages WHERE folder = ?1 AND rules_pending AND uid > 0
             ORDER BY uid",
        )?;
        let found = query.query_map([inbox.0], |row| {
            Ok(Waiting {
                key: MessageKey(row.get(0)?),
                uid: row.get(1)?,
            })
        })?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// Does with a waiting mail what the rules say, writes it down and marks the mail as
    /// seen to, all at once: after a crash it is either all done or all still to do. Nothing
    /// happens if the mail does not wait any more. Returns whether the mail was moved.
    ///
    /// # Errors
    ///
    /// If the database fails. Nothing is changed then.
    pub fn run_rules(
        &mut self,
        key: MessageKey,
        actions: &[(RuleId, Action)],
        now: i64,
    ) -> Result<bool> {
        let change = self.db.transaction()?;
        let waits = change
            .prepare("SELECT 1 FROM messages WHERE id = ?1 AND rules_pending")?
            .exists([key.0])?;
        let mut moved = false;
        if waits && !ran_before(&change, key)? {
            for &step in actions {
                // Written first: a mail that leaves for a folder not known yet is gone here.
                log(&change, key, step, now)?;
                let applied = perform(&change, key, step.1)?;
                moved |= matches!(applied, Applied::Moved { .. } | Applied::Gone);
            }
        }
        done(&change, key)?;
        change.execute("DELETE FROM rule_log WHERE at < ?1", [now - KEPT])?;
        change.commit()?;
        Ok(moved)
    }

    /// What the rules of an address did, the newest first.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn rule_log(&self, account: AccountId) -> Result<Vec<Logged>> {
        let mut query = self.db.prepare(
            "SELECT rule, message, action, target, at, days FROM rule_log WHERE account = ?1
             ORDER BY at DESC, id DESC",
        )?;
        let found = query.query_map([account.0], |row| {
            let target = row.get::<_, Option<i64>>(3)?.map(FolderId);
            let kept = row.get::<_, Option<u16>>(5)?.map(Action::TrashFor);
            let action = action_of(row.get(2)?)
                .or(target.map(Action::MoveTo))
                .or(kept);
            Ok(Logged {
                rule: RuleId(row.get(0)?),
                message: MessageKey(row.get(1)?),
                action: action.ok_or_else(|| unreadable(2))?,
                at: row.get(4)?,
            })
        })?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }
}

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
