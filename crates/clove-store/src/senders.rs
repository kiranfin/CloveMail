//! What the user said about senders: always important, or never.

use clove_core::importance::Choice;
use rusqlite::{OptionalExtension as _, params};

use crate::{MailStore, Result};

/// The stored form: whether it is important.
pub(crate) const fn choice_of(important: bool) -> Choice {
    if important {
        Choice::Always
    } else {
        Choice::Never
    }
}

impl MailStore {
    /// What was said about an address, however it is written.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn sender_choice(&self, address: &str) -> Result<Option<Choice>> {
        let mut query = self
            .db
            .prepare_cached("SELECT important FROM senders WHERE address = ?1")?;
        let said = query.query_row([address], |row| row.get(0)).optional()?;
        Ok(said.map(choice_of))
    }

    /// Every address something was said about, by the alphabet, so that it can be taken back.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn said_senders(&self) -> Result<Vec<(String, Choice)>> {
        let mut query = self
            .db
            .prepare_cached("SELECT address, important FROM senders ORDER BY address")?;
        let rows = query.query_map([], |row| Ok((row.get(0)?, choice_of(row.get(1)?))))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Says something about an address or, with `None`, takes it back. Returns what was
    /// said before. Its mails wait to be judged again.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn set_sender(&mut self, address: &str, to: Option<Choice>) -> Result<Option<Choice>> {
        let before = self.sender_choice(address)?;
        match to {
            Some(choice) => self.db.execute(
                "INSERT INTO senders (address, important) VALUES (?1, ?2)
                 ON CONFLICT (address) DO UPDATE SET important = ?2",
                params![address, choice == Choice::Always],
            )?,
            None => self
                .db
                .execute("DELETE FROM senders WHERE address = ?1", [address])?,
        };
        Ok(before)
    }
}

#[cfg(test)]
#[path = "senders_tests.rs"]
mod tests;
