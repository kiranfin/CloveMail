//! Searching the mails of every account and folder. The newest come first, without ranking.

use std::{
    collections::HashSet,
    sync::atomic::{AtomicBool, Ordering},
};

use clove_core::{
    mail::{FolderId, FolderRole, MessageKey},
    search::{SearchQuery, folder_matches},
};
use rusqlite::{OptionalExtension as _, Row, ToSql, params_from_iter};

use crate::{
    ListedMail, MailStore, Result,
    list::{MORE, listed},
    rows::{role_number, role_of},
};

/// One mail a search found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundMail {
    /// The row, as the inbox shows one.
    pub mail: ListedMail,
    /// In which folder it lies.
    pub folder: FolderId,
    /// Whether files came with it.
    pub has_attachments: bool,
}

/// What a search found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Found {
    /// The newest of them, at most as many as were asked for.
    pub mails: Vec<FoundMail>,
    /// How many there are.
    pub total: usize,
}

/// The conditions of a query and the values that go into their places.
#[derive(Default)]
struct Filter {
    clauses: Vec<String>,
    values: Vec<Box<dyn ToSql>>,
}

impl Filter {
    fn add(&mut self, clause: impl Into<String>) {
        self.clauses.push(clause.into());
    }

    fn add_with(&mut self, clause: &str, value: impl ToSql + 'static) {
        self.add(clause);
        self.values.push(Box::new(value));
    }
}

/// How many mails are gone through before asking again whether the search is still wanted.
const STEP: usize = 1024;

/// The conditions of `query`. The mails of `also` have its words although they are not
/// known here: a server said so.
fn filter(query: &SearchQuery, also: &[MessageKey]) -> Filter {
    let mut filter = Filter::default();
    if let Some(words) = query.match_expression() {
        let ids: Vec<String> = also.iter().map(|key| key.0.to_string()).collect();
        let clause = format!(
            "(messages.id IN (SELECT rowid FROM search WHERE search MATCH ?)
              OR messages.id IN ({}))",
            ids.join(",")
        );
        filter.add_with(&clause, words);
    }
    if query.unread {
        filter.add("NOT seen");
    }
    if query.attachment {
        filter.add("EXISTS (SELECT 1 FROM attachments WHERE message = messages.id)");
    }
    // A day begins when it does where this PC is.
    if let Some(day) = query.from_day {
        filter.add_with("received >= unixepoch(?, 'utc')", day.to_string());
    }
    if let Some(day) = query.before_day {
        filter.add_with("received < unixepoch(?, 'utc')", day.to_string());
    }
    filter
}

/// Which copy of a mail is listed where it lies in several folders: the one of the inbox,
/// then of the user's own folders, and one in spam or trash only if there is no other.
fn copy_order() -> String {
    format!(
        "CASE folders.role WHEN {} THEN 0 WHEN {} THEN 2 WHEN {} THEN 2 ELSE 1 END",
        role_number(FolderRole::Inbox),
        role_number(FolderRole::Spam),
        role_number(FolderRole::Trash),
    )
}

/// What makes two entries the same mail, `None` for one without an id. A `Message-ID` alone
/// is not enough: a stranger can write that of another mail and would hide it.
fn identity(row: &Row) -> rusqlite::Result<Option<(i64, String, i64, i64)>> {
    let id: Option<String> = row.get(2)?;
    let Some(id) = id.filter(|id| !id.is_empty()) else {
        return Ok(None);
    };
    Ok(Some((row.get(1)?, id, row.get(3)?, row.get(4)?)))
}

impl MailStore {
    /// The folders of every account that a typed folder name means.
    fn folders_named(&self, typed: &str) -> Result<Vec<FolderId>> {
        let mut query = self
            .db
            .prepare("SELECT id, name, delimiter, role FROM folders")?;
        let mut rows = query.query([])?;
        let mut found = Vec::new();
        while let Some(row) = rows.next()? {
            let name: String = row.get(1)?;
            let delimiter: Option<String> = row.get(2)?;
            let role = row.get::<_, Option<u8>>(3)?.and_then(role_of);
            if folder_matches(typed, &name, delimiter.as_deref(), role) {
                found.push(FolderId(row.get(0)?));
            }
        }
        Ok(found)
    }

    /// The ids of every mail that fits, the newest first, each mail once.
    fn matching(
        &self,
        query: &SearchQuery,
        also: &[MessageKey],
        stop: &AtomicBool,
    ) -> Result<Vec<i64>> {
        let mut filter = filter(query, also);
        if let Some(typed) = &query.folder {
            let ids = self.folders_named(typed)?;
            let ids: Vec<String> = ids.iter().map(|id| id.0.to_string()).collect();
            filter.add(format!("messages.folder IN ({})", ids.join(",")));
        }
        let sql = format!(
            "SELECT messages.id, folders.account, message_id, received, size
             FROM messages JOIN folders ON folders.id = messages.folder
             WHERE {} ORDER BY received DESC, {}, messages.id DESC",
            filter.clauses.join(" AND "),
            copy_order(),
        );
        let mut query = self.db.prepare(&sql)?;
        let mut rows = query.query(params_from_iter(&filter.values))?;
        let (mut found, mut seen) = (Vec::new(), HashSet::new());
        let mut gone = 0;
        while let Some(row) = rows.next()? {
            gone += 1;
            if gone % STEP == 0 && stop.load(Ordering::Relaxed) {
                return Ok(Vec::new());
            }
            if identity(row)?.is_none_or(|mail| seen.insert(mail)) {
                found.push(row.get(0)?);
            }
        }
        Ok(found)
    }

    /// The mails of a folder with these server numbers, as far as they are known here.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn keys_of(&self, folder: FolderId, uids: &[u32]) -> Result<Vec<MessageKey>> {
        let mut query = self
            .db
            .prepare("SELECT id FROM messages WHERE folder = ?1 AND uid = ?2")?;
        let mut found = Vec::new();
        for uid in uids {
            let key = query.query_row([folder.0, i64::from(*uid)], |row| row.get(0));
            found.extend(key.optional()?.map(MessageKey));
        }
        Ok(found)
    }

    /// Searches every account and folder. A query that asks for nothing finds nothing.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn search(&self, query: &SearchQuery, limit: usize) -> Result<Found> {
        self.search_with(query, &[], limit, &AtomicBool::new(false))
    }

    /// Like [`Self::search`], and the words of the mails of `also` count as found. Once
    /// `stop` is set the answer is not wanted any more, and an empty one comes back soon.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn search_with(
        &self,
        query: &SearchQuery,
        also: &[MessageKey],
        limit: usize,
        stop: &AtomicBool,
    ) -> Result<Found> {
        if query.is_empty() {
            return Ok(Found::default());
        }
        let ids = self.matching(query, also, stop)?;
        let mut row = self.db.prepare_cached(&format!(
            "SELECT messages.id, folders.account, sender_name, sender_address, subject,
                    received, seen, messages.folder, flagged,
                    EXISTS (SELECT 1 FROM attachments WHERE message = messages.id),
                    spam_score, {MORE}
             FROM messages JOIN folders ON folders.id = messages.folder
             WHERE messages.id = ?1"
        ))?;
        let mails = ids.iter().take(limit).map(|id| {
            row.query_row([id], |row| {
                Ok(FoundMail {
                    mail: listed(row)?,
                    folder: FolderId(row.get(7)?),
                    has_attachments: row.get(8)?,
                })
            })
        });
        Ok(Found {
            mails: mails.collect::<rusqlite::Result<_>>()?,
            total: ids.len(),
        })
    }
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
