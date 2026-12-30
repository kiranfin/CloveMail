//! Mails on their way out. Every change of their state goes through the rules of
//! `clove-core` while the database is locked, so that two cannot take the same mail.

use clove_core::{
    compose::{DraftId, Event, State, after, after_restart},
    mail::{AccountId, Server},
};
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params};

use crate::{
    MailStore, Result,
    rows::{failure_number, state_number, state_of, tls_of},
};

/// A mail of the outbox.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboxMail {
    /// Where it stands.
    pub state: State,
    /// Its `Message-ID`, to find it again.
    pub message_id: String,
    /// What goes to the server.
    pub bytes: Vec<u8>,
    /// Recipients the server would not take.
    pub refused: Vec<String>,
}

/// A mail that waits for its time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaitingMail {
    /// Which one.
    pub draft: DraftId,
    /// Who sends it.
    pub account: AccountId,
    /// When, in seconds since 1970.
    pub due: i64,
}

fn state(row: &Row) -> rusqlite::Result<State> {
    state_of(
        row.get("state")?,
        row.get("due")?,
        row.get("attempts")?,
        row.get("failure")?,
    )
}

fn outbox_mail(row: &Row) -> rusqlite::Result<OutboxMail> {
    let refused: String = row.get("refused")?;
    Ok(OutboxMail {
        state: state(row)?,
        message_id: row.get("message_id")?,
        bytes: row.get("bytes")?,
        refused: refused.lines().map(str::to_owned).collect(),
    })
}

/// Writes the state and what belongs to it.
fn set_state(db: &Connection, id: DraftId, state: State) -> Result<()> {
    let (due, attempts, failure) = match state {
        State::Waiting { due, attempts } => (due, attempts, None),
        State::Sending { attempts } => (0, attempts, None),
        State::Failed(why) => (0, 0, Some(failure_number(why))),
        State::Sent | State::Unknown | State::Draft => (0, 0, None),
    };
    db.execute(
        "UPDATE outbox SET state = ?2, due = ?3, attempts = ?4, failure = ?5, settled = 0
         WHERE draft = ?1",
        params![
            id.0,
            state_number(state),
            due,
            u32::try_from(attempts).unwrap_or(u32::MAX),
            failure
        ],
    )?;
    Ok(())
}

/// Notes a mail that went out as one that waits for an answer, if its draft says so.
fn await_answer(db: &Connection, id: DraftId) -> Result<()> {
    db.execute(
        "INSERT OR IGNORE INTO awaited (message_id)
         SELECT trim(outbox.message_id, '<>') FROM outbox
         JOIN drafts ON drafts.id = outbox.draft
         WHERE outbox.draft = ?1 AND drafts.awaits",
        [id.0],
    )?;
    Ok(())
}

impl MailStore {
    /// Puts a saved draft into the outbox, to be sent at `due`. `false` if it is there
    /// already in any state but back in the composer.
    ///
    /// # Errors
    ///
    /// If the database fails or there is no such draft.
    pub fn queue(&mut self, id: DraftId, message_id: &str, bytes: &[u8], due: i64) -> Result<bool> {
        let written = self.db.execute(
            "INSERT INTO outbox (draft, message_id, bytes, state, due, attempts)
             VALUES (?1, ?2, ?3, ?4, ?5, 0)
             ON CONFLICT (draft) DO UPDATE SET message_id = ?2, bytes = ?3, state = ?4,
                 due = ?5, attempts = 0, failure = NULL, refused = '', settled = 0
             WHERE outbox.state = ?6",
            params![
                id.0,
                message_id,
                bytes,
                state_number(State::Waiting { due, attempts: 0 }),
                due,
                state_number(State::Draft),
            ],
        )?;
        Ok(written > 0)
    }

    /// The outbox entry of a draft.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn outbox_mail(&self, id: DraftId) -> Result<Option<OutboxMail>> {
        let found = self
            .db
            .query_row("SELECT * FROM outbox WHERE draft = ?1", [id.0], outbox_mail);
        Ok(found.optional()?)
    }

    /// Lets `event` happen to a mail at time `now`. `None` if it cannot happen there, or
    /// the mail is not in the outbox.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn move_mail(&mut self, id: DraftId, event: Event, now: i64) -> Result<Option<State>> {
        let change = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let found = change.query_row("SELECT * FROM outbox WHERE draft = ?1", [id.0], state);
        let next = found
            .optional()?
            .and_then(|current| after(current, event, now));
        if let Some(next) = next {
            set_state(&change, id, next)?;
            if next == State::Sent {
                await_answer(&change, id)?;
            }
            change.commit()?;
        }
        Ok(next)
    }

    /// Notes which recipients the server would not take.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn note_refused(&mut self, id: DraftId, refused: &[String]) -> Result<()> {
        self.db.execute(
            "UPDATE outbox SET refused = ?2 WHERE draft = ?1",
            params![id.0, refused.join("\n")],
        )?;
        Ok(())
    }

    /// Every mail that waits, the next one first.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn waiting_mails(&self) -> Result<Vec<WaitingMail>> {
        let mut query = self.db.prepare(
            "SELECT outbox.draft, drafts.account, outbox.due FROM outbox
             JOIN drafts ON drafts.id = outbox.draft
             WHERE outbox.state = ?1 ORDER BY outbox.due, outbox.draft",
        )?;
        let waiting = state_number(State::Waiting {
            due: 0,
            attempts: 0,
        });
        let found = query.query_map([waiting], |row| {
            Ok(WaitingMail {
                draft: DraftId(row.get(0)?),
                account: AccountId(row.get(1)?),
                due: row.get(2)?,
            })
        })?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// Once at the start of the program: nothing goes out by surprise, and a mail that was
    /// being sent may have arrived. Returns how many waiting mails became drafts again.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn recover_outbox(&mut self) -> Result<usize> {
        let change = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let entries: Vec<(DraftId, State)> = {
            let mut query = change.prepare("SELECT * FROM outbox")?;
            let found = query.query_map([], |row| Ok((DraftId(row.get("draft")?), state(row)?)))?;
            found.collect::<rusqlite::Result<_>>()?
        };
        let mut drafts = 0;
        for (id, found) in entries {
            let now = after_restart(found);
            if now != found {
                set_state(&change, id, now)?;
                drafts += usize::from(now == State::Draft);
            }
        }
        change.commit()?;
        Ok(drafts)
    }

    /// The server an account sends through, if one was saved for it.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn sending_server(&self, account: AccountId) -> Result<Option<Server>> {
        let found = self.db.query_row(
            "SELECT smtp_host, smtp_port, smtp_tls FROM accounts
             WHERE id = ?1 AND smtp_host != ''",
            [account.0],
            |row| {
                Ok(Server {
                    host: row.get(0)?,
                    port: row.get(1)?,
                    tls: tls_of(row.get(2)?),
                })
            },
        );
        Ok(found.optional()?)
    }
}

#[cfg(test)]
mod tests;
