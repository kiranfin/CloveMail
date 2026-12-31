//! Mails while they are written. A draft that is on its way out cannot be changed, so that
//! what is sent and what is kept stay the same mail.

use clove_core::{
    compose::{Draft, DraftId, State, Thread},
    mail::AccountId,
};
use rusqlite::{OptionalExtension, Row, params};

use crate::{
    MailStore, Result,
    draft_files::{files_of, note_files},
    rows::{joined, split, state_number},
    saved_drafts::drop_copy,
};

pub(crate) fn draft(row: &Row) -> rusqlite::Result<Draft> {
    let account = AccountId(row.get("account")?);
    let mut draft = Draft::new(account, row.get("sender")?);
    draft.to = split(&row.get::<_, String>("recipients")?);
    draft.cc = split(&row.get::<_, String>("copies")?);
    draft.bcc = split(&row.get::<_, String>("blind_copies")?);
    draft.subject = row.get("subject")?;
    draft.text = row.get("text")?;
    let cursor = row.get::<_, u32>("cursor")?;
    draft.cursor = usize::try_from(cursor).unwrap_or_default();
    draft.thread = Thread {
        in_reply_to: row.get("in_reply_to")?,
        references: row
            .get::<_, String>("refs")?
            .lines()
            .map(str::to_owned)
            .collect(),
    };
    draft.awaits_reply = row.get("awaits")?;
    Ok(draft)
}

impl MailStore {
    /// Saves a new draft, or the changes of one, at time `now`. `None` if it is gone or on
    /// its way out, and nothing is written then.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn save_draft(
        &mut self,
        id: Option<DraftId>,
        draft: &Draft,
        now: i64,
    ) -> Result<Option<DraftId>> {
        let change = self.db.transaction()?;
        // Another account has another drafts folder; the copy in the old one has to go.
        if let Some(id) = id {
            let leaving: bool = change.query_row(
                "SELECT EXISTS (SELECT 1 FROM outbox WHERE draft = ?1 AND state != ?2)",
                params![id.0, state_number(State::Draft)],
                |row| row.get(0),
            )?;
            if !leaving {
                drop_copy(&change, id, Some(draft.account))?;
            }
        }
        let written = change.execute(
            "INSERT INTO drafts (id, account, sender, recipients, copies, blind_copies,
                 subject, text, cursor, in_reply_to, refs, changed, awaits)
             SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?14
             WHERE ?1 IS NULL OR (
                 EXISTS (SELECT 1 FROM drafts WHERE id = ?1) AND
                 NOT EXISTS (SELECT 1 FROM outbox WHERE draft = ?1 AND state != ?13))
             ON CONFLICT (id) DO UPDATE SET account = ?2, sender = ?3, recipients = ?4,
                 copies = ?5, blind_copies = ?6, subject = ?7, text = ?8, cursor = ?9,
                 in_reply_to = ?10, refs = ?11, changed = ?12, awaits = ?14",
            params![
                id.map(|id| id.0),
                draft.account.0,
                draft.from,
                joined(&draft.to),
                joined(&draft.cc),
                joined(&draft.bcc),
                draft.subject,
                draft.text,
                u32::try_from(draft.cursor).unwrap_or(u32::MAX),
                draft.thread.in_reply_to,
                draft.thread.references.join("\n"),
                now,
                state_number(State::Draft),
                draft.awaits_reply,
            ],
        )?;
        let saved = id.unwrap_or_else(|| DraftId(change.last_insert_rowid()));
        if written > 0 {
            note_files(&change, saved, &draft.files)?;
        }
        change.commit()?;
        Ok((written > 0).then_some(saved))
    }

    /// The draft as it was saved, `None` if there is none.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn draft(&self, id: DraftId) -> Result<Option<Draft>> {
        let found = self
            .db
            .query_row("SELECT * FROM drafts WHERE id = ?1", [id.0], draft);
        let Some(mut found) = found.optional()? else {
            return Ok(None);
        };
        found.files = files_of(&self.db, id)?;
        Ok(Some(found))
    }
}

#[cfg(test)]
mod tests {
    use clove_core::{
        compose::{Draft, Thread},
        mail::Mailbox,
    };

    use crate::testing::{Scratch, inbox};

    #[test]
    fn a_draft_comes_back_as_it_was_and_can_be_changed() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, _) = inbox(&mut store);
        let mut draft = Draft::new(account, "jo@example.org".to_owned());
        draft.to = vec![Mailbox::new("Max", "max@example.org")];
        draft.bcc = vec![Mailbox::new("", "kim@example.org")];
        draft.subject = "Hi".to_owned();
        draft.text = "Line\nLine".to_owned();
        draft.cursor = 3;
        draft.thread = Thread {
            in_reply_to: Some("b@x".to_owned()),
            references: vec!["a@x".to_owned(), "b@x".to_owned()],
        };

        let id = store.save_draft(None, &draft, 1).unwrap().unwrap();
        assert_eq!(store.draft(id).unwrap().as_ref(), Some(&draft));

        draft.subject = "Changed".to_owned();
        assert_eq!(store.save_draft(Some(id), &draft, 2).unwrap(), Some(id));
        assert_eq!(store.draft(id).unwrap(), Some(draft));
    }

    #[test]
    fn a_draft_that_is_gone_is_not_brought_back() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, _) = inbox(&mut store);
        let draft = Draft::new(account, "jo@example.org".to_owned());
        let id = store.save_draft(None, &draft, 1).unwrap().unwrap();
        store.remove_account(account).unwrap();

        assert_eq!(store.save_draft(Some(id), &draft, 2).unwrap(), None);
        assert_eq!(store.draft(id).unwrap(), None);
    }
}
