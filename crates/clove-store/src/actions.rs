//! What the user did that the server does not know yet. It shows at once and waits here.

use clove_core::mail::{Action, FolderId, MessageKey};
use rusqlite::{Connection, OptionalExtension as _, Row, params};

use crate::{
    MailStore, Result, deadlines, moves,
    rows::{action_number, action_of, unreadable},
    rules,
};

/// What became of an action on a mail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Applied {
    /// Nothing: it is gone, was so already, or cannot go there.
    Unchanged,
    /// A flag changed.
    Marked,
    /// It went to another folder and can be moved back from there.
    Moved {
        /// Where it was.
        from: FolderId,
    },
    /// It left for a folder the store does not know yet.
    Gone,
}

/// An action on its way to the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingAction {
    /// Which entry, to report it as done.
    pub id: i64,
    /// The mail's number on the server.
    pub uid: u32,
    /// What to do with it.
    pub action: Action,
    /// The local mail it was done with.
    pub message: Option<MessageKey>,
    /// The folder it moves to, where the store knows it.
    pub target: Option<FolderId>,
}

const SELECT: &str = "SELECT id, uid, action, message, target FROM pending_actions";

fn pending(row: &Row) -> rusqlite::Result<PendingAction> {
    let number = row.get(2)?;
    let target = row.get::<_, Option<i64>>(4)?.map(FolderId);
    let action = match action_of(number) {
        Some(action) => action,
        None => moves::to_folder(number, target).ok_or_else(|| unreadable(2))?,
    };
    Ok(PendingAction {
        id: row.get(0)?,
        uid: row.get(1)?,
        action,
        message: row.get::<_, Option<i64>>(3)?.map(MessageKey),
        target,
    })
}

/// The actions waiting for one mail, in the order they were made.
pub(crate) fn waiting(db: &Connection, folder: FolderId, uid: u32) -> Result<Vec<Action>> {
    let sql = format!("{SELECT} WHERE folder = ?1 AND uid = ?2 ORDER BY id");
    let mut query = db.prepare_cached(&sql)?;
    let found = query.query_map(params![folder.0, uid], pending)?;
    let found = found.map(|one| one.map(|one| one.action));
    Ok(found.collect::<rusqlite::Result<_>>()?)
}

/// Notes an action for the server.
pub(crate) fn queue(
    db: &Connection,
    (folder, uid): (FolderId, u32),
    action: Action,
    message: MessageKey,
    target: Option<FolderId>,
) -> Result<()> {
    db.execute(
        "INSERT INTO pending_actions (folder, uid, action, message, target)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            folder.0,
            uid,
            action_number(action),
            message.0,
            target.map(|t| t.0)
        ],
    )?;
    Ok(())
}

/// Does something with a mail and notes it for the server, inside a change that is already
/// under way.
pub(crate) fn perform(db: &Connection, key: MessageKey, action: Action) -> Result<Applied> {
    let found: Option<(i64, i64)> = db
        .query_row(
            "SELECT folder, uid FROM messages WHERE id = ?1",
            [key.0],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((folder, uid)) = found else {
        return Ok(Applied::Unchanged);
    };
    let at = (FolderId(folder), u32::try_from(uid).ok());
    Ok(match action {
        Action::SetSeen(_) | Action::Star => {
            moves::mark(db, key, at, action)?;
            Applied::Marked
        }
        Action::SetImportant(important) => {
            db.execute(
                "UPDATE messages SET rule_choice = ?2 WHERE id = ?1",
                params![key.0, important],
            )?;
            Applied::Marked
        }
        // The deadline is kept apart, the move itself is like any other to the trash.
        Action::TrashFor(_) => moves::move_mail(db, key, at, Action::Trash)?,
        _ => moves::move_mail(db, key, at, action)?,
    })
}

impl MailStore {
    /// Does something with a mail here and notes it for the server. A moved mail changes its
    /// folder at once and keeps its entry. Nothing happens if the mail is gone, or if it
    /// cannot go to where it shall. The rules leave a mail alone once the user moved it.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn apply(&mut self, key: MessageKey, action: Action) -> Result<Applied> {
        let change = self.db.transaction()?;
        // A mail the user moves loses the deadline a rule gave it. Read while it is here.
        let deadline = deadlines::of(&change, key)?;
        let applied = perform(&change, key, action)?;
        if action.moves() {
            rules::done(&change, key)?;
        }
        if matches!(applied, Applied::Moved { .. } | Applied::Gone) {
            deadlines::forget(&change, deadline)?;
        }
        change.commit()?;
        Ok(applied)
    }

    /// What waits for one folder, the oldest first.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn pending_actions(&self, folder: FolderId) -> Result<Vec<PendingAction>> {
        let sql = format!("{SELECT} WHERE folder = ?1 ORDER BY id");
        let mut query = self.db.prepare(&sql)?;
        let found = query.query_map([folder.0], pending)?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// Forgets an action that reached the server, or that never can.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn finish_action(&mut self, id: i64) -> Result<()> {
        self.db
            .execute("DELETE FROM pending_actions WHERE id = ?1", [id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Scratch, envelope, inbox, save};

    #[test]
    fn a_read_mark_shows_at_once_and_wins_until_the_server_has_it() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (_, folder) = inbox(&mut store);
        let new = envelope(1, "x");
        let key = save(&mut store, folder, &new).unwrap();

        store.apply(key, Action::SetSeen(true)).unwrap();
        // The server still says unread.
        save(&mut store, folder, &new);
        assert!(store.message(key).unwrap().unwrap().flags.seen);

        let pending = store.pending_actions(folder).unwrap();
        assert_eq!(pending.len(), 1);
        store.finish_action(pending[0].id).unwrap();
        save(&mut store, folder, &new);
        assert!(!store.message(key).unwrap().unwrap().flags.seen);
    }

    #[test]
    fn a_moved_mail_stays_away_while_the_server_still_has_it() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (_, folder) = inbox(&mut store);
        let new = envelope(1, "x");
        let key = save(&mut store, folder, &new).unwrap();

        store.apply(key, Action::Trash).unwrap();

        assert_eq!(save(&mut store, folder, &new), None);
        assert_eq!(store.inbox(i64::MAX).unwrap().len(), 0);
        let pending = store.pending_actions(folder).unwrap();
        assert_eq!((pending[0].uid, pending[0].action), (1, Action::Trash));
    }

    #[test]
    fn an_action_on_a_mail_that_is_gone_does_nothing() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (_, folder) = inbox(&mut store);

        store.apply(MessageKey(3), Action::Archive).unwrap();

        assert_eq!(store.pending_actions(folder).unwrap().len(), 0);
    }
}
