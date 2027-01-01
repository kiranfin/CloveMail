//! A damaged database made anew. What exists only on this PC is carried over, as far as it can
//! still be read. The mails themselves come from the server again.
//!
//! The app only asks for it; it happens at the next start, before anything has the file open.

use std::{
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
};

use rusqlite::{Connection, ErrorCode, params_from_iter, types::Value};

use crate::{MailStore, Result, StoreError};

/// The tables that hold what no server has, each after the ones it points at.
const KEPT: &[&str] = &[
    "accounts",
    "folders",
    "opened",
    "drafts",
    "draft_files",
    "outbox",
    "discarded_drafts",
    "rules",
    "rule_log",
    "contacts",
    "senders",
    "awaited",
    "spam_words",
    "spam_learned",
    "trash_emptying",
    "trash_deadlines",
];

/// The folders are read anew, and no rule runs on what is in them by then.
const FORGET_WHAT_WAS_READ: &str =
    "UPDATE folders SET uidvalidity = 0, modseq = 0, total = NULL, rules_after = NULL";

/// `database` with `ending` added to its name.
fn beside(database: &Path, ending: &str) -> PathBuf {
    let mut name = OsString::from(database.as_os_str());
    name.push(ending);
    PathBuf::from(name)
}

/// Has the database made anew at the next start.
///
/// # Errors
///
/// If that cannot be noted.
pub fn ask_rebuild(database: &Path) -> io::Result<()> {
    fs::write(beside(database, ".rebuild"), "")
}

/// Whether the file is damaged somewhere. Reads all of it, so not on the window thread.
#[must_use]
pub fn is_damaged(database: &Path) -> bool {
    let checked = Connection::open(database)
        .and_then(|db| db.query_row("PRAGMA quick_check(1)", [], |row| row.get::<_, String>(0)));
    match checked {
        Ok(said) => said != "ok",
        Err(error) => matches!(StoreError::from(error), StoreError::Damaged),
    }
}

/// Makes the database anew if that was asked for. The damaged file is kept beside it. Cut off
/// at any moment, the next call goes on.
///
/// # Errors
///
/// If the new database cannot be written; the old one stays then.
pub fn rebuild_if_asked(database: &Path) -> Result<()> {
    let asked = beside(database, ".rebuild");
    if !asked.exists() {
        return Ok(());
    }
    let new = beside(database, ".new");
    // Without the old file an earlier try was cut off after the new one was finished.
    if database.exists() {
        for ending in ["", "-wal", "-shm"] {
            remove(&beside(&new, ending))?;
        }
        keep_draft_files(database)?;
        carry_over(database, &new)?;
        set_aside(database)?;
    }
    if new.exists() {
        fs::rename(&new, database).map_err(StoreError::File)?;
    }
    remove(&asked)
}

fn remove(file: &Path) -> Result<()> {
    match fs::remove_file(file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(StoreError::File(error)),
        _ => Ok(()),
    }
}

/// The log of the old file first: it must never meet the new one.
fn set_aside(database: &Path) -> Result<()> {
    let damaged = beside(database, ".damaged");
    for ending in ["-wal", "-shm", ""] {
        let from = beside(database, ending);
        if from.exists() {
            fs::rename(from, beside(&damaged, ending)).map_err(StoreError::File)?;
        }
    }
    Ok(())
}

/// A copy of the files of drafts: one whose draft cannot be read is otherwise swept away.
fn keep_draft_files(database: &Path) -> Result<()> {
    let folder = database.with_file_name("draft-files");
    let Ok(files) = fs::read_dir(&folder) else {
        return Ok(());
    };
    let copies = database.with_file_name("draft-files.damaged");
    fs::create_dir_all(&copies).map_err(StoreError::File)?;
    for file in files {
        let file = file.map_err(StoreError::File)?;
        fs::copy(file.path(), copies.join(file.file_name())).map_err(StoreError::File)?;
    }
    Ok(())
}

fn carry_over(from: &Path, to: &Path) -> Result<()> {
    // Makes the tables of today.
    drop(MailStore::open(to)?);
    let old = Connection::open(from)?;
    let mut new = Connection::open(to)?;
    new.execute_batch("PRAGMA foreign_keys = OFF;")?;
    let change = new.transaction()?;
    for table in KEPT {
        match copy(&old, &change, table) {
            Ok(()) => {}
            // What was read until there stays. No room to write is another matter.
            Err(error) if error.sqlite_error_code() == Some(ErrorCode::DiskFull) => {
                return Err(StoreError::Full);
            }
            Err(error) => tracing::warn!(table, %error, "not all of a table could be read"),
        }
    }
    change.execute_batch(FORGET_WHAT_WAS_READ)?;
    crate::schema::remove_orphans(&change)?;
    change.commit()?;
    Ok(())
}

fn columns(db: &Connection, table: &str) -> rusqlite::Result<Vec<String>> {
    let mut query = db.prepare("SELECT name FROM pragma_table_info(?1)")?;
    let found = query.query_map([table], |row| row.get(0))?;
    found.collect()
}

/// Copies one table row by row, the columns both have.
fn copy(old: &Connection, new: &Connection, table: &str) -> rusqlite::Result<()> {
    let there = columns(new, table)?;
    let mut shared = columns(old, table)?;
    shared.retain(|column| there.contains(column));
    if shared.is_empty() {
        return Ok(());
    }
    let names = shared.join(", ");
    let marks = vec!["?"; shared.len()].join(", ");
    let mut read = old.prepare(&format!("SELECT {names} FROM {table}"))?;
    let mut write = new.prepare(&format!(
        "INSERT OR IGNORE INTO {table} ({names}) VALUES ({marks})"
    ))?;
    let mut rows = read.query([])?;
    while let Some(row) = rows.next()? {
        let values = (0..shared.len()).map(|at| row.get::<_, Value>(at));
        let values: Vec<Value> = values.collect::<rusqlite::Result<_>>()?;
        write.execute(params_from_iter(values))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
