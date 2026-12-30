//! Moving a mail between folders before the server knows. The entry goes to the other folder
//! at once and keeps its id, so that an open reader, undo and the search index are not lost.
//! Until the server has named its new number, it has none, which is written as its id with a
//! minus in front.

use clove_core::mail::{Action, FolderId, MessageKey};
use rusqlite::{Connection, OptionalExtension as _, params};

use crate::{
    Applied, MailStore, PendingAction, Result,
    actions::queue,
    rows::{action_number, role_number},
};

/// The number a move to a named folder is written with.
const TO_FOLDER: u8 = 4;

pub(crate) fn to_folder(number: u8, target: Option<FolderId>) -> Option<Action> {
    target.filter(|_| number == TO_FOLDER).map(Action::MoveTo)
}

/// A move of this mail that the server has not heard of, with where it starts.
fn unsent(db: &Connection, key: MessageKey) -> Result<Option<(i64, FolderId, u32)>> {
    let found = db.query_row(
        "SELECT id, folder, uid FROM pending_actions WHERE message = ?1 AND action BETWEEN 2 AND 4
         ORDER BY id DESC",
        [key.0],
        |row| Ok((row.get(0)?, FolderId(row.get(1)?), row.get(2)?)),
    );
    Ok(found.optional()?)
}

/// The folder `action` takes a mail of `from` to: a selectable one of the same account.
/// `None` if the store knows none.
fn target(db: &Connection, from: FolderId, action: Action) -> Result<Option<FolderId>> {
    let (named, role) = match action {
        Action::MoveTo(folder) => (Some(folder.0), None),
        _ => (None, action.role().map(role_number)),
    };
    let found = db.query_row(
        "SELECT id FROM folders
         WHERE account = (SELECT account FROM folders WHERE id = ?1)
           AND selectable AND (id = ?2 OR role = ?3)",
        params![from.0, named, role],
        |row| row.get(0).map(FolderId),
    );
    Ok(found.optional()?)
}

fn put_into(db: &Connection, key: MessageKey, folder: FolderId, uid: i64) -> Result<()> {
    db.execute(
        "UPDATE messages SET folder = ?2, uid = ?3 WHERE id = ?1",
        params![key.0, folder.0, uid],
    )?;
    Ok(())
}

/// Marks a mail as read, unread or starred and notes it. One that is on its way somewhere is
/// marked where it still is, before it goes.
pub(crate) fn mark(
    db: &Connection,
    key: MessageKey,
    (folder, uid): (FolderId, Option<u32>),
    action: Action,
) -> Result<()> {
    db.execute(
        "UPDATE messages SET seen = coalesce(?2, seen), flagged = flagged OR ?3 WHERE id = ?1",
        params![
            key.0,
            match action {
                Action::SetSeen(seen) => Some(seen),
                _ => None,
            },
            action == Action::Star
        ],
    )?;
    if let Some(uid) = uid {
        return queue(db, (folder, uid), action, key, None);
    }
    let Some((id, from, uid)) = unsent(db, key)? else {
        return Ok(());
    };
    queue(db, (from, uid), action, key, None)?;
    // Behind the mark: once moved, the old number names nothing.
    db.execute(
        "UPDATE pending_actions SET id = (SELECT max(id) + 1 FROM pending_actions)
         WHERE id = ?1",
        [id],
    )?;
    Ok(())
}

/// Moves a mail here and notes it.
pub(crate) fn move_mail(
    db: &Connection,
    key: MessageKey,
    (folder, uid): (FolderId, Option<u32>),
    action: Action,
) -> Result<Applied> {
    let to = target(db, folder, action)?;
    if to == Some(folder) || (to.is_none() && matches!(action, Action::MoveTo(_))) {
        return Ok(Applied::Unchanged);
    }
    // Where it is on the server, and the move that already waits for it.
    let (start, waiting) = match uid {
        Some(uid) => ((folder, uid), None),
        None => match unsent(db, key)? {
            Some((id, from, uid)) => ((from, uid), Some(id)),
            // Sent and not found again yet: there is nothing to name it by.
            None => return Ok(Applied::Unchanged),
        },
    };
    if let Some(id) = waiting {
        db.execute("DELETE FROM pending_actions WHERE id = ?1", [id])?;
    }
    // Back to where the server still has it: nothing has to be sent.
    if to == Some(start.0) {
        put_into(db, key, start.0, i64::from(start.1))?;
        return Ok(Applied::Moved { from: folder });
    }
    match to {
        Some(to) => put_into(db, key, to, -key.0)?,
        // The server makes the folder; the look there brings the mail back.
        None => {
            db.execute("DELETE FROM messages WHERE id = ?1", [key.0])?;
        }
    }
    queue(db, start, action, key, to)?;
    Ok(to.map_or(Applied::Gone, |_| Applied::Moved { from: folder }))
}

/// Writes down the number the server gave a mail that was moved.
fn number(db: &Connection, key: MessageKey, folder: FolderId, uid: u32) -> Result<()> {
    // A look that was quicker may have saved it as a new one.
    db.execute(
        "DELETE FROM messages WHERE folder = ?1 AND uid = ?2 AND id != ?3",
        params![folder.0, uid, key.0],
    )?;
    db.execute(
        "UPDATE messages SET uid = ?3 WHERE id = ?1 AND folder = ?2",
        params![key.0, folder.0, uid],
    )?;
    Ok(())
}

/// The mail the move of `done` was for is now in `to` as `uid`, but the user has meanwhile
/// taken it elsewhere or back. That is noted for the server, from where it is now.
fn move_on(db: &Connection, key: MessageKey, (to, uid): (FolderId, u32)) -> Result<()> {
    let folder: Option<i64> = db
        .query_row(
            "SELECT folder FROM messages WHERE id = ?1",
            [key.0],
            |row| row.get(0),
        )
        .optional()?;
    let Some(folder) = folder.map(FolderId) else {
        return Ok(());
    };
    if folder == to {
        return number(db, key, to, uid);
    }
    put_into(db, key, folder, -key.0)?;
    queue(db, (to, uid), Action::MoveTo(folder), key, Some(folder))
}

impl MailStore {
    /// A move reached the server, which gave the mail the number `uid`, if it said so.
    /// Returns the folder where something now waits for it, if the user went on meanwhile.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn finish_move(
        &mut self,
        from: FolderId,
        done: &PendingAction,
        uid: Option<u32>,
    ) -> Result<Option<FolderId>> {
        let change = self.db.transaction()?;
        let was_waiting = change.execute(
            "DELETE FROM pending_actions WHERE id = ?1 AND action = ?2 AND target IS ?3",
            params![
                done.id,
                action_number(done.action),
                done.target.map(|t| t.0)
            ],
        )? > 0;
        let mut follow = None;
        if let (Some(key), Some(to), Some(uid)) = (done.message, done.target, uid) {
            // What was noted for it since goes to where it is now.
            let redirected = change.execute(
                "UPDATE pending_actions SET folder = ?3, uid = ?4
                 WHERE folder = ?1 AND uid = ?2",
                params![from.0, done.uid, to.0, uid],
            )?;
            if redirected > 0 {
                change.execute(
                    "DELETE FROM pending_actions WHERE folder = ?1 AND target = ?1",
                    [to.0],
                )?;
                follow = Some(to);
            }
            if was_waiting {
                number(&change, key, to, uid)?;
            } else if redirected == 0 {
                move_on(&change, key, (to, uid))?;
                follow = Some(to);
            }
        }
        change.commit()?;
        Ok(follow)
    }

    /// The server did not take a move. The entry without a number goes; the next look at the
    /// folder it came from brings the mail back.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn refuse_move(&mut self, done: &PendingAction) -> Result<()> {
        let change = self.db.transaction()?;
        change.execute("DELETE FROM pending_actions WHERE id = ?1", [done.id])?;
        if let Some(key) = done.message {
            change.execute("DELETE FROM messages WHERE id = ?1 AND uid < 0", [key.0])?;
        }
        change.commit()?;
        Ok(())
    }

    /// The mails of a folder that were moved there, are sent, and still have no number. A
    /// look at the folder that starts now has to find them.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn unnumbered(&self, folder: FolderId) -> Result<Vec<MessageKey>> {
        let mut query = self.db.prepare(
            "SELECT id FROM messages WHERE folder = ?1 AND uid < 0 AND NOT EXISTS
                 (SELECT 1 FROM pending_actions WHERE message = messages.id AND action BETWEEN 2 AND 4)",
        )?;
        let found = query.query_map([folder.0], |row| row.get(0).map(MessageKey))?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// Removes those of [`Self::unnumbered`] that the look did not find.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn drop_unnumbered(&mut self, keys: &[MessageKey]) -> Result<()> {
        let change = self.db.transaction()?;
        for key in keys {
            change.execute("DELETE FROM messages WHERE id = ?1 AND uid < 0", [key.0])?;
        }
        change.commit()?;
        Ok(())
    }
}

/// Gives a moved mail without a number the one a look found, if they are the same mail.
pub(crate) fn adopt(
    db: &Connection,
    folder: FolderId,
    uid: u32,
    message_id: Option<&str>,
) -> Result<()> {
    let Some(id) = message_id.filter(|id| !id.is_empty()) else {
        return Ok(());
    };
    db.prepare_cached(
        "UPDATE messages SET uid = ?2 WHERE id =
             (SELECT id FROM messages AS moved
              WHERE folder = ?1 AND uid < 0 AND message_id = ?3 AND NOT EXISTS
                  (SELECT 1 FROM pending_actions WHERE message = moved.id AND action BETWEEN 2 AND 4)
              LIMIT 1)
         AND NOT EXISTS (SELECT 1 FROM messages WHERE folder = ?1 AND uid = ?2)",
    )?
    .execute(params![folder.0, uid, id])?;
    Ok(())
}

#[cfg(test)]
#[path = "moves_tests.rs"]
mod tests;
