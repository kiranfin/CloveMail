//! What the user did that the server does not know yet. It shows at once and waits here.

use clove_core::mail::{Action, FolderId, MessageKey};
use rusqlite::{Connection, OptionalExtension as _, params};

use crate::{
    MailStore, Result,
    rows::{action_number, action_of, unreadable},
};

/// An action on its way to the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingAction {
    /// Which entry, to report it as done.
    pub id: i64,
    /// Where the mail is on the server.
    pub folder: FolderId,
    /// Its number there.
    pub uid: u32,
    /// What to do with it.
    pub action: Action,
}

/// The actions waiting for one mail, in the order they were made.
pub(crate) fn waiting(db: &Connection, folder: FolderId, uid: u32) -> Result<Vec<Action>> {
    let mut query = db.prepare_cached(
        "SELECT action FROM pending_actions WHERE folder = ?1 AND uid = ?2 ORDER BY id",
    )?;
    let found = query.query_map(params![folder.0, uid], |row| {
        action_of(row.get(0)?).ok_or_else(|| unreadable(0))
    })?;
    Ok(found.collect::<rusqlite::Result<_>>()?)
}

impl MailStore {
    /// Does something with a mail here and notes it for the server. A moved mail leaves the
    /// list at once. Nothing happens if the mail is gone.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn apply(&mut self, key: MessageKey, action: Action) -> Result<()> {
        let change = self.db.transaction()?;
        let found: Option<(i64, u32)> = change
            .query_row(
                "SELECT folder, uid FROM messages WHERE id = ?1",
                [key.0],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let Some((folder, uid)) = found else {
            return Ok(());
        };
        match action {
            Action::SetSeen(seen) => change.execute(
                "UPDATE messages SET seen = ?2 WHERE id = ?1",
                params![key.0, seen],
            )?,
            Action::Archive | Action::Trash => {
                change.execute("DELETE FROM messages WHERE id = ?1", [key.0])?
            }
        };
        change.execute(
            "INSERT INTO pending_actions (folder, uid, action) VALUES (?1, ?2, ?3)",
            params![folder, uid, action_number(action)],
        )?;
        change.commit()?;
        Ok(())
    }

    /// Everything that waits, the oldest first.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn pending_actions(&self) -> Result<Vec<PendingAction>> {
        let mut query = self
            .db
            .prepare("SELECT id, folder, uid, action FROM pending_actions ORDER BY id")?;
        let found = query.query_map([], |row| {
            Ok(PendingAction {
                id: row.get(0)?,
                folder: FolderId(row.get(1)?),
                uid: row.get(2)?,
                action: action_of(row.get(3)?).ok_or_else(|| unreadable(3))?,
            })
        })?;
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

        let pending = store.pending_actions().unwrap();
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
        assert_eq!(store.inbox(None).unwrap().len(), 0);
        let pending = store.pending_actions().unwrap();
        assert_eq!((pending[0].uid, pending[0].action), (1, Action::Trash));
    }

    #[test]
    fn an_action_on_a_mail_that_is_gone_does_nothing() {
        let scratch = Scratch::new();
        let mut store = scratch.store();

        store.apply(MessageKey(3), Action::Archive).unwrap();

        assert_eq!(store.pending_actions().unwrap().len(), 0);
    }
}
