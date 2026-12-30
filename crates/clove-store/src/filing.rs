//! What is left to do on the server: the sent folder of mails that went out, and the copy
//! of a draft that is kept there.

use clove_core::{
    compose::{DraftId, State},
    mail::AccountId,
};
use rusqlite::{OptionalExtension, params};

use crate::{MailStore, Result, rows::state_number};

/// A mail whose sent folder has to be looked at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unsettled {
    /// Which one.
    pub draft: DraftId,
    /// Whose sent folder.
    pub account: AccountId,
    /// The server took it, or it is unknown whether it did.
    pub state: State,
}

/// The copy of a draft on the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerDraft {
    /// Its number in the drafts folder.
    pub uid: u32,
    /// The numbering that number belongs to.
    pub uidvalidity: u32,
}

impl MailStore {
    /// The mails that were sent, or may have been, since their sent folder was looked at.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn unsettled_mails(&self) -> Result<Vec<Unsettled>> {
        let mut query = self.db.prepare(
            "SELECT outbox.draft, drafts.account, outbox.state FROM outbox
             JOIN drafts ON drafts.id = outbox.draft
             WHERE NOT outbox.settled AND outbox.state IN (?1, ?2) ORDER BY outbox.draft",
        )?;
        let sent = state_number(State::Sent);
        let found = query.query_map([sent, state_number(State::Unknown)], |row| {
            Ok(Unsettled {
                draft: DraftId(row.get(0)?),
                account: AccountId(row.get(1)?),
                state: if row.get::<_, u8>(2)? == sent {
                    State::Sent
                } else {
                    State::Unknown
                },
            })
        })?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// Notes that the sent folder has been looked at.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn settle(&mut self, id: DraftId) -> Result<()> {
        self.db
            .execute("UPDATE outbox SET settled = 1 WHERE draft = ?1", [id.0])?;
        Ok(())
    }

    /// Whether the provider of an account was seen to file sent mails by itself. `None`
    /// before the first one.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn files_sent(&self, account: AccountId) -> Result<Option<bool>> {
        let found = self.db.query_row(
            "SELECT files_sent FROM accounts WHERE id = ?1",
            [account.0],
            |row| row.get(0),
        );
        Ok(found.optional()?.flatten())
    }

    /// Notes what the provider did with the last sent mail.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn set_files_sent(&mut self, account: AccountId, files: bool) -> Result<()> {
        self.db.execute(
            "UPDATE accounts SET files_sent = ?2 WHERE id = ?1",
            params![account.0, files],
        )?;
        Ok(())
    }

    /// The name shown beside the sender address, empty if none was chosen.
    ///
    /// # Errors
    ///
    /// If the database fails or there is no such account.
    pub fn sender_name(&self, account: AccountId) -> Result<String> {
        let found = self.db.query_row(
            "SELECT sender_name FROM accounts WHERE id = ?1",
            [account.0],
            |row| row.get(0),
        )?;
        Ok(found)
    }

    /// Where the server keeps its copy of a draft, `None` if it has none.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn server_draft(&self, id: DraftId) -> Result<Option<ServerDraft>> {
        let found = self.db.query_row(
            "SELECT server_uid, server_uidvalidity FROM drafts
             WHERE id = ?1 AND server_uid IS NOT NULL",
            [id.0],
            |row| {
                Ok(ServerDraft {
                    uid: row.get(0)?,
                    uidvalidity: row.get(1)?,
                })
            },
        );
        Ok(found.optional()?)
    }

    /// Notes where the server keeps its copy of a draft.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn set_server_draft(&mut self, id: DraftId, copy: Option<ServerDraft>) -> Result<()> {
        self.db.execute(
            "UPDATE drafts SET server_uid = ?2, server_uidvalidity = ?3 WHERE id = ?1",
            params![
                id.0,
                copy.map(|copy| copy.uid),
                copy.map(|copy| copy.uidvalidity)
            ],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use clove_core::compose::{Draft, Event};

    use super::*;
    use crate::testing::{Scratch, inbox};

    #[test]
    fn a_mail_is_unsettled_after_each_change_that_may_have_sent_it() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, _) = inbox(&mut store);
        let draft = Draft::new(account, "jo@example.org".to_owned());
        let id = store.save_draft(None, &draft, 0).unwrap().unwrap();
        store.queue(id, "<a@x>", b"x", 0).unwrap();
        assert_eq!(store.unsettled_mails().unwrap(), []);

        store.move_mail(id, Event::Start, 0).unwrap();
        store.move_mail(id, Event::NoAnswer, 0).unwrap();
        assert_eq!(store.unsettled_mails().unwrap()[0].state, State::Unknown);
        store.settle(id).unwrap();
        assert_eq!(store.unsettled_mails().unwrap(), []);

        store.move_mail(id, Event::FoundSent, 0).unwrap();
        assert_eq!(store.unsettled_mails().unwrap()[0].state, State::Sent);
    }

    #[test]
    fn what_the_server_has_of_a_draft_and_its_provider_is_remembered() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, _) = inbox(&mut store);
        let draft = Draft::new(account, "jo@example.org".to_owned());
        let id = store.save_draft(None, &draft, 0).unwrap().unwrap();
        assert_eq!(store.server_draft(id).unwrap(), None);
        assert_eq!(store.files_sent(account).unwrap(), None);
        assert_eq!(store.sender_name(account).unwrap(), "");
        let copy = ServerDraft {
            uid: 4,
            uidvalidity: 9,
        };

        store.set_server_draft(id, Some(copy)).unwrap();
        store.save_draft(Some(id), &draft, 1).unwrap();
        store.set_files_sent(account, true).unwrap();

        assert_eq!(
            store.server_draft(id).unwrap(),
            Some(copy),
            "kept on saving"
        );
        assert_eq!(store.files_sent(account).unwrap(), Some(true));
    }
}
