//! The drafts as a whole: which there are, throwing one away, and the copies on the server
//! that have to go with that.

use clove_core::{
    compose::{Draft, DraftId, State},
    mail::AccountId,
};
use rusqlite::{Connection, params};

use crate::{
    MailStore, Result, ServerDraft, draft_files::files_of, drafts::draft, rows::state_number,
};

/// A draft in the list of drafts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedDraft {
    /// Which one.
    pub id: DraftId,
    /// What it holds.
    pub draft: Draft,
    /// When it was last saved, in seconds since 1970.
    pub changed: i64,
}

/// A server copy that has to be removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Discarded {
    /// The number of this note.
    pub id: i64,
    /// Whose drafts folder.
    pub account: AccountId,
    /// Which mail there.
    pub copy: ServerDraft,
}

/// Notes the server copy of the draft `id` for removal, unless it belongs to `keep`, and
/// forgets it at the draft.
pub(crate) fn drop_copy(db: &Connection, id: DraftId, keep: Option<AccountId>) -> Result<()> {
    let params = params![id.0, keep.map(|account| account.0)];
    let which = "id = ?1 AND server_uid IS NOT NULL AND account IS NOT ?2";
    db.execute(
        &format!(
            "INSERT INTO discarded_drafts (account, uid, uidvalidity)
             SELECT account, server_uid, server_uidvalidity FROM drafts WHERE {which}"
        ),
        params,
    )?;
    db.execute(
        &format!("UPDATE drafts SET server_uid = NULL, server_uidvalidity = NULL WHERE {which}"),
        params,
    )?;
    Ok(())
}

impl MailStore {
    /// The drafts that are not on their way out, the newest first.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn drafts(&self) -> Result<Vec<SavedDraft>> {
        let mut query = self.db.prepare(
            "SELECT * FROM drafts WHERE NOT EXISTS
                 (SELECT 1 FROM outbox WHERE outbox.draft = drafts.id AND outbox.state != ?1)
             ORDER BY changed DESC, id DESC",
        )?;
        let found = query.query_map([state_number(State::Draft)], |row| {
            Ok(SavedDraft {
                id: DraftId(row.get("id")?),
                draft: draft(row)?,
                changed: row.get("changed")?,
            })
        })?;
        let mut found: Vec<SavedDraft> = found.collect::<rusqlite::Result<_>>()?;
        for saved in &mut found {
            saved.draft.files = files_of(&self.db, saved.id)?;
        }
        Ok(found)
    }

    /// Throws a draft away, its server copy included. `false` if it is on its way out, and
    /// it stays then.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn discard_draft(&mut self, id: DraftId) -> Result<bool> {
        let change = self.db.transaction()?;
        let leaving: bool = change.query_row(
            "SELECT EXISTS (SELECT 1 FROM outbox WHERE draft = ?1 AND state != ?2)",
            params![id.0, state_number(State::Draft)],
            |row| row.get(0),
        )?;
        if leaving {
            return Ok(false);
        }
        drop_copy(&change, id, None)?;
        let files = files_of(&change, id)?;
        change.execute("DELETE FROM drafts WHERE id = ?1", [id.0])?;
        change.commit()?;
        self.forget_files(&files);
        Ok(true)
    }

    /// Notes where the server of `account` keeps the copy just uploaded. If the draft is
    /// gone or belongs to another account by now, the copy is noted for removal instead and
    /// this returns `false`.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn keep_server_draft(
        &mut self,
        id: DraftId,
        account: AccountId,
        copy: ServerDraft,
    ) -> Result<bool> {
        let change = self.db.transaction()?;
        let kept = change.execute(
            "UPDATE drafts SET server_uid = ?3, server_uidvalidity = ?4
             WHERE id = ?1 AND account = ?2",
            params![id.0, account.0, copy.uid, copy.uidvalidity],
        )? > 0;
        if !kept {
            change.execute(
                "INSERT INTO discarded_drafts (account, uid, uidvalidity)
                 SELECT ?1, ?2, ?3 WHERE EXISTS (SELECT 1 FROM accounts WHERE id = ?1)",
                params![account.0, copy.uid, copy.uidvalidity],
            )?;
        }
        change.commit()?;
        Ok(kept)
    }

    /// The server copies that still have to be removed.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn discarded_drafts(&self) -> Result<Vec<Discarded>> {
        let mut query = self
            .db
            .prepare("SELECT id, account, uid, uidvalidity FROM discarded_drafts ORDER BY id")?;
        let found = query.query_map([], |row| {
            Ok(Discarded {
                id: row.get(0)?,
                account: AccountId(row.get(1)?),
                copy: ServerDraft {
                    uid: row.get(2)?,
                    uidvalidity: row.get(3)?,
                },
            })
        })?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// Notes that a server copy is gone.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn forget_discarded(&mut self, id: i64) -> Result<()> {
        self.db
            .execute("DELETE FROM discarded_drafts WHERE id = ?1", [id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
