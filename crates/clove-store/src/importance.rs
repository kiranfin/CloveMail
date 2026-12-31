//! Judges stored mails by the rules of `clove_core::importance` and keeps the result with
//! them. Which mails wait for it is noted by triggers of the database.

use std::time::{Duration, Instant};

use clove_core::{
    importance::{Choice, Facts, LoginCode, Reason, VERSION, Verdict, assess},
    kinds::{Kind, kind_of},
    mail::{FolderRole, Message, MessageKey},
    mail_html, spam,
};
use jiff::{Timestamp, civil::Date, tz::TimeZone};
use rusqlite::{OptionalExtension as _, Transaction, TransactionBehavior, params};

use crate::{MailStore, Result, rows::role_number, senders::choice_of};

/// The most mails judged while the database is held, however quick they are.
const BATCH: i64 = 500;

fn reason_name(reason: Reason) -> String {
    let name = match reason {
        Reason::Starred => "starred",
        Reason::AlwaysImportant => "always",
        Reason::NeverImportant => "never",
        Reason::Spam => "spam",
        Reason::ReplyToMine => "reply",
        Reason::KnownSender => "known",
        Reason::OnlyMe => "only_me",
        Reason::Deadline(day) => return format!("deadline {day}"),
        Reason::Question => "question",
        Reason::Urgent => "urgent",
        Reason::CopyOnly => "copy",
        Reason::List => "list",
        Reason::NoReply => "no_reply",
    };
    name.to_owned()
}

/// The sign that was stored under `name`.
pub(crate) fn reason_named(name: &str) -> Option<Reason> {
    if let Some(day) = name.strip_prefix("deadline ") {
        return day.parse().ok().map(Reason::Deadline);
    }
    let all = [
        Reason::Starred,
        Reason::AlwaysImportant,
        Reason::NeverImportant,
        Reason::Spam,
        Reason::ReplyToMine,
        Reason::KnownSender,
        Reason::OnlyMe,
        Reason::Question,
        Reason::Urgent,
        Reason::CopyOnly,
        Reason::List,
        Reason::NoReply,
    ];
    all.into_iter().find(|&reason| reason_name(reason) == name)
}

pub(crate) const fn kind_number(kind: Kind) -> u8 {
    match kind {
        Kind::Collaboration => 0,
        Kind::Personal => 1,
        Kind::Orders => 2,
        Kind::Newsletters => 3,
        Kind::Other => 4,
    }
}

/// The day of a second since 1970 where the user is.
pub(crate) fn day_of(second: i64, zone: &TimeZone) -> Date {
    let time = Timestamp::from_second(second).unwrap_or_default();
    zone.to_datetime(time).date()
}

/// The plain text and the HTML of a mail, as far as it has them.
type Written = (Option<String>, Option<String>);

impl MailStore {
    /// Judges mails that wait for it, the newest first, until `within` has passed. At least
    /// one is judged, so that it always gets on. Returns how many, 0 when none wait.
    ///
    /// # Errors
    ///
    /// If the database fails. Nothing of the batch is kept then.
    pub fn judge_waiting(&mut self, zone: &TimeZone, within: Duration) -> Result<usize> {
        // A look without the lock first, since mostly nothing waits.
        if self.unjudged(1)?.is_empty() {
            return Ok(0);
        }
        let start = Instant::now();
        // Held from the reading to the writing, so that no change slips in between.
        let change = Transaction::new_unchecked(&self.db, TransactionBehavior::Immediate)?;
        let mine = self.own_addresses()?;
        let mut done = 0;
        for key in self.unjudged(BATCH)? {
            self.judge_one(key, zone, &mine)?;
            done += 1;
            if start.elapsed() >= within {
                break;
            }
        }
        change.commit()?;
        Ok(done)
    }

    /// Judges one mail at once, such as one that just arrived.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn judge_importance(&mut self, key: MessageKey, zone: &TimeZone) -> Result<()> {
        let change = Transaction::new_unchecked(&self.db, TransactionBehavior::Immediate)?;
        let mine = self.own_addresses()?;
        self.judge_one(key, zone, &mine)?;
        change.commit()?;
        Ok(())
    }

    /// Up to `most` of the mails that wait to be judged, in the order they are taken.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn unjudged(&self, most: i64) -> Result<Vec<MessageKey>> {
        let mut query = self.db.prepare_cached(
            "SELECT id FROM messages WHERE judged < ?1 ORDER BY judged, received DESC LIMIT ?2",
        )?;
        let found = query.query_map(params![VERSION, most], |row| row.get(0).map(MessageKey))?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    fn judge_one(&self, key: MessageKey, zone: &TimeZone, mine: &[String]) -> Result<()> {
        let Some(mail) = self.message(key)? else {
            return Ok(());
        };
        let verdict = self.verdict_on(&mail, zone, mine)?;
        let sentence = self.sentence_of(&mail, verdict.code.is_some())?;
        let kind = kind_of(&mail.envelope, mail.envelope.bulk);
        self.keep(key, &verdict, kind, sentence.as_deref())
    }

    fn verdict_on(&self, mail: &Message, zone: &TimeZone, mine: &[String]) -> Result<Verdict> {
        let envelope = &mail.envelope;
        let text = self.readable_text(mail.key)?;
        Ok(assess(&Facts {
            envelope,
            text: text.as_deref().unwrap_or(&mail.preview),
            day: day_of(envelope.received, zone),
            mine,
            starred: mail.flags.flagged,
            reply_to_mine: self.answers_mine(envelope.in_reply_to.as_deref())?,
            known_sender: self.written_to(envelope.from.address())?,
            bulk: envelope.bulk,
            urgent: envelope.urgent,
            spam: self.counts_as_spam(mail)?,
            choice: Choice::combined(
                self.sender_choice(envelope.from.address())?,
                self.rule_choice(mail.key)?,
            ),
        }))
    }

    fn rule_choice(&self, key: MessageKey) -> Result<Option<Choice>> {
        let mut query = self
            .db
            .prepare_cached("SELECT rule_choice FROM messages WHERE id = ?1")?;
        let said: Option<bool> = query.query_row([key.0], |row| row.get(0))?;
        Ok(said.map(choice_of))
    }

    /// What a reader would see, `None` while the content is not loaded.
    pub(crate) fn readable_text(&self, key: MessageKey) -> Result<Option<String>> {
        let body = self.written(key)?;
        Ok(body.map(|(text, html)| mail_html::readable(text.as_deref(), html.as_deref())))
    }

    /// The plain text and the HTML of a mail without its pictures, `None` while the content
    /// is not loaded.
    pub(crate) fn written(&self, key: MessageKey) -> Result<Option<Written>> {
        let mut query = self
            .db
            .prepare_cached("SELECT text, html FROM bodies WHERE message = ?1")?;
        let body = query.query_row([key.0], |row| Ok((row.get(0)?, row.get(1)?)));
        Ok(body.optional()?)
    }

    fn answers_mine(&self, replied_to: Option<&str>) -> Result<bool> {
        let Some(id) = replied_to.filter(|id| !id.is_empty()) else {
            return Ok(false);
        };
        let found = self
            .db
            .prepare_cached(
                "SELECT 1 FROM messages JOIN folders ON folders.id = messages.folder
                 WHERE messages.message_id = ?1 AND folders.role = ?2",
            )?
            .exists(params![id, role_number(FolderRole::Sent)])?;
        Ok(found)
    }

    /// Whether it lies in the spam folder or the filter marks it.
    pub(crate) fn counts_as_spam(&self, mail: &Message) -> Result<bool> {
        let filed = self.lies_in(mail, FolderRole::Spam)?;
        let score = self.spam_score(mail.key)?;
        Ok(filed || score.is_some_and(|score| spam::Verdict::of(score) != spam::Verdict::Good))
    }

    /// Whether the folder of the mail has this use.
    pub(crate) fn lies_in(&self, mail: &Message, role: FolderRole) -> Result<bool> {
        let found = self
            .db
            .prepare_cached("SELECT 1 FROM folders WHERE id = ?1 AND role = ?2")?
            .exists(params![mail.folder.0, role_number(role)])?;
        Ok(found)
    }

    fn keep(
        &self,
        key: MessageKey,
        verdict: &Verdict,
        kind: Kind,
        sentence: Option<&str>,
    ) -> Result<()> {
        let reasons: Vec<String> = verdict.reasons.iter().copied().map(reason_name).collect();
        self.db
            .prepare_cached(
                "UPDATE messages SET judged = ?2, important = ?3, points = ?4, reasons = ?5,
                 code = ?6, kind = ?7, sentence = ?8 WHERE id = ?1",
            )?
            .execute(params![
                key.0,
                VERSION,
                verdict.important,
                verdict.points,
                reasons.join(","),
                verdict.code.as_ref().map(LoginCode::as_str),
                kind_number(kind),
                sentence,
            ])?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "importance_tests.rs"]
mod tests;
