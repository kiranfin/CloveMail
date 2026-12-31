//! What the start page shows: the important mails that are open, the codes to sign in that
//! just came, and what else is new, by kind.

use std::collections::HashMap;

use clove_core::{
    importance::{Choice, Reason, named_day},
    kinds::Kind,
    mail::{self, AccountId, FolderRole, Mailbox, MessageKey},
    today::{CODE_FOR, OPEN_FOR, order},
};
use jiff::{civil::Date, tz::TimeZone};
use rusqlite::{Row, params};

use crate::{
    Awaited, MailStore, Result,
    importance::{day_of, kind_number, reason_named},
    rows::role_number,
};

/// An important mail that nothing was done with yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    /// Which mail.
    pub key: MessageKey,
    /// Of which address.
    pub account: AccountId,
    /// The sender.
    pub from: Mailbox,
    /// The subject, empty if there is none.
    pub subject: String,
    /// When it came, in seconds since 1970.
    pub received: i64,
    /// Why it is important, the reason that weighs most.
    pub reason: Option<Reason>,
    /// Every sign it shows.
    pub reasons: Vec<Reason>,
    /// What the user said about its sender.
    pub choice: Option<Choice>,
    /// The day it names.
    pub deadline: Option<Date>,
    /// Its first words.
    pub opening: String,
    /// The sentence of it that matters most, stored with its verdict.
    pub sentence: Option<String>,
    /// It was put aside and its time has come.
    pub returned: bool,
}

/// A code to sign in that just came.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginLine {
    /// Which mail brought it.
    pub key: MessageKey,
    /// Who sent it.
    pub from: Mailbox,
    /// The code.
    pub code: String,
    /// When it came, in seconds since 1970.
    pub received: i64,
}

/// The new mails of one kind that can wait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    /// What they are about.
    pub kind: Kind,
    /// Which they are, the newest first.
    pub mails: Vec<MessageKey>,
}

/// Everything the start page shows of the mails.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Today {
    /// The important mails, in the order they are listed.
    pub tasks: Vec<Task>,
    /// The codes, the newest first.
    pub codes: Vec<LoginLine>,
    /// The kinds that have new mails, in the order of the list of kinds.
    pub waiting: Vec<Waiting>,
    /// The own mails that wait for an answer, the longest first.
    pub awaited: Vec<Awaited>,
    /// When each address was last up to date.
    pub synced: HashMap<AccountId, i64>,
}

/// The mails of the inboxes that may still be open. The start page asks for them every few
/// seconds, so the recent and the returned ones are each looked up by their own index
/// instead of going through all mails.
///
/// An answer of the user is either marked on the mail or lies in a sent folder.
const OPEN: &str = "
SELECT messages.*, folders.account
FROM messages JOIN folders ON folders.id = messages.folder
WHERE messages.id IN (
        SELECT recent.id FROM folders AS box
        CROSS JOIN messages AS recent ON recent.folder = box.id
        WHERE box.role = ?1 AND recent.received >= ?2
        UNION
        SELECT back.id FROM folders AS box
        CROSS JOIN messages AS back ON back.folder = box.id
        WHERE box.role = ?1 AND back.snoozed_until >= ?2)
    AND (snoozed_until IS NULL OR snoozed_until <= ?4)
    AND NOT done AND NOT answered
    AND NOT EXISTS (
        SELECT 1 FROM messages AS reply JOIN folders AS sent ON sent.id = reply.folder
        WHERE reply.in_reply_to = messages.message_id AND sent.role = ?3)
ORDER BY received DESC, messages.id DESC";

/// A mail of an inbox that may show on the start page.
struct Candidate {
    task: Task,
    reasons: Vec<Reason>,
    code: Option<String>,
    important: bool,
    seen: bool,
    judged: bool,
    kind: u8,
}

fn candidate(row: &Row) -> rusqlite::Result<Candidate> {
    let text = |column| row.get::<_, String>(column);
    let reasons: Vec<Reason> = text("reasons")?
        .split(',')
        .filter_map(reason_named)
        .collect();
    let deadline = reasons.iter().find_map(|reason| match reason {
        Reason::Deadline(day) => Some(*day),
        _ => None,
    });
    let task = Task {
        key: MessageKey(row.get("id")?),
        account: AccountId(row.get("account")?),
        from: Mailbox::new(&text("sender_name")?, &text("sender_address")?),
        subject: row.get("subject")?,
        received: row.get("received")?,
        reason: Reason::leading(&reasons),
        reasons: reasons.clone(),
        choice: None,
        deadline,
        opening: row.get("preview")?,
        sentence: row.get("sentence")?,
        returned: row.get::<_, Option<i64>>("snoozed_until")?.is_some(),
    };
    Ok(Candidate {
        task,
        reasons,
        code: row.get("code")?,
        important: row.get("important")?,
        seen: row.get("seen")?,
        judged: row.get::<_, i64>("judged")? > 0,
        kind: row.get("kind")?,
    })
}

impl Today {
    /// Puts a mail where it belongs at `now`, so that a new one is shown only once.
    fn take(&mut self, one: Candidate, now: i64) {
        let task = one.task;
        let code = one.code.filter(|_| task.received >= now - CODE_FOR);
        let has_code = code.is_some();
        if let Some(code) = code {
            self.codes.push(LoginLine {
                key: task.key,
                from: task.from.clone(),
                code,
                received: task.received,
            });
        }
        if one.important || task.returned {
            self.tasks.push(task);
        } else if !has_code && !one.seen && one.judged && !one.reasons.contains(&Reason::Spam) {
            let kind = Kind::ALL.into_iter().find(|&k| kind_number(k) == one.kind);
            let group = self.waiting.iter_mut().find(|w| Some(w.kind) == kind);
            if let Some(group) = group {
                group.mails.push(task.key);
            }
        }
    }
}

impl MailStore {
    /// What the start page shows at `now`, in seconds since 1970, to a user in `zone`: the
    /// mails of all inboxes that came or came back in the last days, were not answered and
    /// not ticked off, and do not wait for later.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn today(&self, now: i64, zone: &TimeZone) -> Result<Today> {
        let mut today = Today {
            waiting: Kind::ALL
                .map(|kind| Waiting {
                    kind,
                    mails: Vec::new(),
                })
                .into(),
            synced: self.synced()?,
            awaited: self.awaited()?,
            ..Today::default()
        };
        let mut query = self.db.prepare_cached(OPEN)?;
        let wanted = params![
            role_number(FolderRole::Inbox),
            now - OPEN_FOR,
            role_number(FolderRole::Sent),
            now
        ];
        for found in query.query_map(wanted, candidate)? {
            today.take(found?, now);
        }
        today.waiting.retain(|group| !group.mails.is_empty());
        // Only the important ones need their text.
        for task in &mut today.tasks {
            self.read_task(task, zone)?;
        }
        order(&mut today.tasks, |task| (task.deadline, task.received));
        Ok(today)
    }

    /// Adds the first words of a mail, and its day where a sign that decides alone, such as
    /// a star, left the text unread.
    fn read_task(&self, task: &mut Task, zone: &TimeZone) -> Result<()> {
        task.choice = self.sender_choice(task.from.address())?;
        let text = self.readable_text(task.key)?;
        let read = text.as_deref().unwrap_or(&task.opening);
        if task.deadline.is_none() && task.reason.is_some_and(|reason| reason.points() == 0) {
            let day = day_of(task.received, zone);
            task.deadline = named_day(&task.subject, read, day);
        }
        if let Some(text) = text {
            task.opening = mail::preview(&text);
        }
        Ok(())
    }

    /// Ticks a mail off on the start page, or takes that back.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn set_done(&mut self, key: MessageKey, done: bool) -> Result<()> {
        self.db.execute(
            "UPDATE messages SET done = ?2 WHERE id = ?1",
            params![key.0, done],
        )?;
        Ok(())
    }

    /// Notes that an address is up to date at `now`.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn set_synced(&mut self, account: AccountId, now: i64) -> Result<()> {
        self.db.execute(
            "UPDATE accounts SET synced = ?2 WHERE id = ?1",
            params![account.0, now],
        )?;
        Ok(())
    }

    fn synced(&self) -> Result<HashMap<AccountId, i64>> {
        let mut query = self
            .db
            .prepare_cached("SELECT id, synced FROM accounts WHERE synced IS NOT NULL")?;
        let found = query.query_map([], |row| Ok((AccountId(row.get(0)?), row.get(1)?)))?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }
}

#[cfg(test)]
#[path = "today_tests.rs"]
mod tests;
