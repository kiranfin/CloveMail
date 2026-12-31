//! What the spam filter has learned, and what it thinks of a mail.

use clove_core::{
    mail::{AccountId, MessageKey},
    spam::{Clues, NEEDED, Tally, never_spam, score},
};
use rusqlite::{Connection, OptionalExtension as _, params};

use crate::{MailStore, Result};

/// The learned mails that are the one with this key, whatever folder it is in now.
const LEARNED_FROM: &str = "
SELECT spam_learned.id, spam_learned.spam, spam_learned.words FROM messages
JOIN folders ON folders.id = messages.folder
JOIN spam_learned ON spam_learned.account = folders.account
    AND (spam_learned.message = messages.id
        OR (spam_learned.message_id = messages.message_id
            AND spam_learned.received = messages.received))
WHERE messages.id = ?1";

/// One mail as it was learned.
struct Learned {
    id: i64,
    spam: bool,
    words: String,
}

fn learned(db: &Connection, sql: &str, of: Option<i64>) -> Result<Vec<Learned>> {
    let mut query = db.prepare(sql)?;
    let found = query.query_map(rusqlite::params_from_iter(of), |row| {
        Ok(Learned {
            id: row.get(0)?,
            spam: row.get(1)?,
            words: row.get(2)?,
        })
    })?;
    Ok(found.collect::<rusqlite::Result<_>>()?)
}

/// Takes away from the counts exactly what these mails added.
fn take_back(db: &Connection, mails: &[Learned]) -> Result<()> {
    let mut less = db.prepare_cached(
        "UPDATE spam_words SET spam = spam - ?2, good = good - ?3 WHERE word = ?1",
    )?;
    let mut drop_unused =
        db.prepare_cached("DELETE FROM spam_words WHERE word = ?1 AND spam = 0 AND good = 0")?;
    for mail in mails {
        for word in mail.words.lines() {
            less.execute(params![word, mail.spam, !mail.spam])?;
            drop_unused.execute([word])?;
        }
        db.execute("DELETE FROM spam_learned WHERE id = ?1", [mail.id])?;
    }
    Ok(())
}

fn learned_totals(db: &Connection) -> Result<Tally> {
    Ok(db.query_row(
        "SELECT count(*) FILTER (WHERE spam), count(*) FILTER (WHERE NOT spam)
         FROM spam_learned",
        [],
        |row| {
            Ok(Tally {
                spam: row.get(0)?,
                good: row.get(1)?,
            })
        },
    )?)
}

impl MailStore {
    /// Learns that a mail is spam or is not. What was learned from it before is taken back
    /// first, so that the last word counts. Nothing happens if the mail is gone.
    ///
    /// # Errors
    ///
    /// If the database fails. Nothing is changed then.
    pub fn learn(&mut self, key: MessageKey, spam: bool) -> Result<()> {
        let Some(mail) = self.message(key)? else {
            return Ok(());
        };
        let clues = Clues::of(&mail.envelope, self.body(key)?.as_ref());
        let change = self.db.transaction()?;
        take_back(&change, &learned(&change, LEARNED_FROM, Some(key.0))?)?;
        change.execute(
            "INSERT INTO spam_learned
                 (account, message, message_id, received, spam, words)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                mail.account.0,
                key.0,
                mail.envelope.message_id,
                mail.envelope.received,
                spam,
                clues.to_lines()
            ],
        )?;
        let mut more = change.prepare_cached(
            "INSERT INTO spam_words (word, spam, good) VALUES (?1, ?2, ?3)
             ON CONFLICT (word) DO UPDATE SET spam = spam + ?2, good = good + ?3",
        )?;
        for word in clues.iter() {
            more.execute(params![word, spam, !spam])?;
        }
        drop(more);
        change.commit()?;
        Ok(())
    }

    /// Takes back what was learned from a mail, as if it had never been said.
    ///
    /// # Errors
    ///
    /// If the database fails. Nothing is changed then.
    pub fn unlearn(&mut self, key: MessageKey) -> Result<()> {
        let change = self.db.transaction()?;
        take_back(&change, &learned(&change, LEARNED_FROM, Some(key.0))?)?;
        change.commit()?;
        Ok(())
    }

    /// Forgets what was learned: from the mails of one address, or everything.
    ///
    /// # Errors
    ///
    /// If the database fails. Nothing is changed then.
    pub fn forget_learned(&mut self, account: Option<AccountId>) -> Result<()> {
        let change = self.db.transaction()?;
        if let Some(account) = account {
            let sql = "SELECT id, spam, words FROM spam_learned WHERE account = ?1";
            take_back(&change, &learned(&change, sql, Some(account.0))?)?;
        } else {
            change.execute_batch(
                "DELETE FROM spam_learned; DELETE FROM spam_words;
                 UPDATE messages SET spam_score = NULL;",
            )?;
        }
        change.commit()?;
        Ok(())
    }

    /// How many mails of each kind were learned.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn learned(&self) -> Result<Tally> {
        learned_totals(&self.db)
    }

    /// Whether enough mails of both kinds were learned for the filter to say anything.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn spam_ready(&self) -> Result<bool> {
        let totals = learned_totals(&self.db)?;
        Ok(totals.spam >= NEEDED && totals.good >= NEEDED)
    }

    /// Looks how much a mail looks like spam and keeps the answer with it. `None` while the
    /// filter has learned too little, or if the mail is gone.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn judge(&mut self, key: MessageKey) -> Result<Option<f64>> {
        let Some(mail) = self.message(key)? else {
            return Ok(None);
        };
        let totals = learned_totals(&self.db)?;
        let known = self.written_to(mail.envelope.from.address())?;
        let said = learned(&self.db, LEARNED_FROM, Some(key.0))?;
        let found = if let Some(said) = said.first() {
            // The user's own word on this mail is not guessed at again.
            Some(f64::from(u8::from(said.spam)))
        } else if never_spam(known, mail.envelope.checks) {
            score(totals, []).map(|_| 0.0)
        } else {
            let clues = Clues::of(&mail.envelope, self.body(key)?.as_ref());
            score(totals, self.tallies(&clues)?)
        };
        self.db.execute(
            "UPDATE messages SET spam_score = ?2 WHERE id = ?1",
            params![key.0, found],
        )?;
        Ok(found)
    }

    fn tallies(&self, clues: &Clues) -> Result<Vec<Tally>> {
        let mut query = self
            .db
            .prepare_cached("SELECT spam, good FROM spam_words WHERE word = ?1")?;
        let mut found = Vec::new();
        for word in clues.iter() {
            let tally = query.query_row([word], |row| {
                Ok(Tally {
                    spam: row.get(0)?,
                    good: row.get(1)?,
                })
            });
            found.extend(tally.optional()?);
        }
        Ok(found)
    }

    /// What the filter thought of a mail when it looked last.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn spam_score(&self, key: MessageKey) -> Result<Option<f64>> {
        let found = self.db.query_row(
            "SELECT spam_score FROM messages WHERE id = ?1",
            [key.0],
            |row| row.get(0),
        );
        Ok(found.optional()?.flatten())
    }
}

#[cfg(test)]
#[path = "spam_tests.rs"]
mod tests;
