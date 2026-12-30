//! The outbox as the window shows it, and clearing away what was sent.

use clove_core::compose::{Draft, DraftId, State};
use rusqlite::params;

use crate::{
    MailStore, Result,
    draft_files::files_of,
    drafts::draft,
    rows::{state_number, state_of},
};

/// A mail of the outbox with what was written in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeavingMail {
    /// Which one.
    pub id: DraftId,
    /// Where it stands.
    pub state: State,
    /// Whether the sent folder was looked at since the state last changed.
    pub settled: bool,
    /// Recipients the server would not take.
    pub refused: Vec<String>,
    /// What was written, without its files.
    pub draft: Draft,
}

impl MailStore {
    /// Every mail that is on its way out or went out just now, the oldest first.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn leaving_mails(&self) -> Result<Vec<LeavingMail>> {
        let mut query = self.db.prepare(
            "SELECT drafts.*, outbox.state, outbox.due, outbox.attempts, outbox.failure,
                    outbox.settled, outbox.refused
             FROM outbox JOIN drafts ON drafts.id = outbox.draft
             WHERE outbox.state != ?1 ORDER BY outbox.draft",
        )?;
        let found = query.query_map([state_number(State::Draft)], |row| {
            let refused: String = row.get("refused")?;
            Ok(LeavingMail {
                id: DraftId(row.get("id")?),
                state: state_of(
                    row.get("state")?,
                    row.get("due")?,
                    row.get("attempts")?,
                    row.get("failure")?,
                )?,
                settled: row.get("settled")?,
                refused: refused.lines().map(str::to_owned).collect(),
                draft: draft(row)?,
            })
        })?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// Removes a mail that was sent and whose sent folder has been looked at, with its
    /// draft and files. Anything else stays.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn remove_sent(&mut self, id: DraftId) -> Result<()> {
        let change = self.db.transaction()?;
        let files = files_of(&change, id)?;
        let gone = change.execute(
            "DELETE FROM drafts WHERE id = ?1 AND EXISTS
                 (SELECT 1 FROM outbox WHERE draft = ?1 AND state = ?2 AND settled)",
            params![id.0, state_number(State::Sent)],
        )?;
        change.commit()?;
        if gone > 0 {
            self.forget_files(&files);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use clove_core::compose::Event;

    use super::*;
    use crate::testing::{Scratch, inbox};

    #[test]
    fn a_mail_is_listed_while_it_leaves_and_removed_once_it_was_filed() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, _) = inbox(&mut store);
        let mut draft = Draft::new(account, "jo@example.org".to_owned());
        draft.subject = "Hi".to_owned();
        let id = store.save_draft(None, &draft, 0).unwrap().unwrap();
        store.queue(id, "<a@x>", b"x", 5).unwrap();

        let listed = store.leaving_mails().unwrap();
        assert_eq!(listed[0].draft.subject, "Hi");
        assert!(matches!(listed[0].state, State::Waiting { due: 5, .. }));

        store.move_mail(id, Event::Start, 5).unwrap();
        store.move_mail(id, Event::Accepted, 5).unwrap();
        store.remove_sent(id).unwrap();
        assert!(store.draft(id).unwrap().is_some(), "not filed yet");

        store.settle(id).unwrap();
        store.remove_sent(id).unwrap();
        assert_eq!(store.draft(id).unwrap(), None);
        assert_eq!(store.leaving_mails().unwrap(), []);
    }
}
