//! The files of drafts: copies in a folder beside the database, and their names in it.

use std::{
    collections::HashSet,
    fs,
    io::{self, Write as _},
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use clove_core::{
    compose::{DraftFile, DraftId},
    mail::{AccountId, media_type_of, safe_file_name},
};
use rusqlite::{Connection, params};

use crate::{MailStore, Result, StoreError};

/// The files of the draft `id`, in the order they were added.
pub(crate) fn files_of(db: &Connection, id: DraftId) -> rusqlite::Result<Vec<DraftFile>> {
    let mut query = db.prepare(
        "SELECT name, media_type, size, path FROM draft_files WHERE draft = ?1 ORDER BY id",
    )?;
    let found = query.query_map([id.0], |row| {
        Ok(DraftFile {
            name: row.get(0)?,
            media_type: row.get(1)?,
            size: u64::try_from(row.get::<_, i64>(2)?).unwrap_or_default(),
            stored: row.get(3)?,
        })
    })?;
    found.collect()
}

/// Writes which files the draft `id` has now.
pub(crate) fn note_files(db: &Connection, id: DraftId, files: &[DraftFile]) -> Result<()> {
    db.execute("DELETE FROM draft_files WHERE draft = ?1", [id.0])?;
    for file in files {
        db.execute(
            "INSERT INTO draft_files (draft, name, media_type, size, path)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                id.0,
                file.name,
                file.media_type,
                number(file.size),
                file.stored
            ],
        )?;
    }
    Ok(())
}

/// A size as the database holds it.
fn number(size: u64) -> i64 {
    i64::try_from(size).unwrap_or(i64::MAX)
}

/// A name no other copy has had, which says nothing about the file.
fn new_name() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format!("{}-{}-{number}", since.as_nanos(), std::process::id())
}

impl MailStore {
    fn files_folder(&self) -> Result<PathBuf> {
        let database = self.db.path().ok_or(StoreError::Damaged)?;
        Ok(PathBuf::from(database).with_file_name("draft-files"))
    }

    /// Keeps a copy of a file for a draft. It belongs to none until that draft is saved
    /// with it. `media_type` is told by the name if it is not known.
    ///
    /// # Errors
    ///
    /// If the copy cannot be written.
    pub fn keep_file(
        &self,
        name: &str,
        media_type: Option<&str>,
        data: &[u8],
    ) -> Result<DraftFile> {
        let folder = self.files_folder()?;
        fs::create_dir_all(&folder).map_err(StoreError::File)?;
        let name = safe_file_name(name);
        let stored = new_name();
        fs::File::create_new(folder.join(&stored))
            .and_then(|mut file| file.write_all(data))
            .map_err(StoreError::File)?;
        Ok(DraftFile {
            media_type: media_type
                .unwrap_or_else(|| media_type_of(&name))
                .to_owned(),
            size: data.len() as u64,
            name,
            stored,
        })
    }

    /// The content of a file of a draft.
    ///
    /// # Errors
    ///
    /// If the copy cannot be read.
    pub fn file_content(&self, file: &DraftFile) -> Result<Vec<u8>> {
        fs::read(self.files_folder()?.join(&file.stored)).map_err(StoreError::File)
    }

    /// Removes the copies of these files. One that cannot be removed now goes with the next
    /// sweep.
    pub(crate) fn forget_files(&self, files: &[DraftFile]) {
        let Ok(folder) = self.files_folder() else {
            return;
        };
        for file in files {
            if let Err(error) = fs::remove_file(folder.join(&file.stored))
                && error.kind() != io::ErrorKind::NotFound
            {
                tracing::warn!(kind = ?error.kind(), "a file of a draft stays");
            }
        }
    }

    /// Removes every copy no draft has. Only for the start of the program, while no draft
    /// is open that has files it was not saved with yet.
    ///
    /// # Errors
    ///
    /// If the database or the folder cannot be read.
    pub fn sweep_files(&self) -> Result<()> {
        let mut query = self.db.prepare("SELECT path FROM draft_files")?;
        let used = query.query_map([], |row| row.get::<_, String>(0))?;
        let used: HashSet<String> = used.collect::<rusqlite::Result<_>>()?;
        let entries = match fs::read_dir(self.files_folder()?) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(StoreError::File(error)),
        };
        for entry in entries.filter_map(std::result::Result::ok) {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !used.contains(&name) && fs::remove_file(entry.path()).is_err() {
                tracing::warn!("a file without a draft stays");
            }
        }
        Ok(())
    }

    /// The most bytes the server of an account takes in one mail, once it has said so.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn size_limit(&self, account: AccountId) -> Result<Option<u64>> {
        let mut query = self
            .db
            .prepare("SELECT smtp_limit FROM accounts WHERE id = ?1 AND smtp_limit > 0")?;
        let mut found = query.query_map([account.0], |row| row.get::<_, i64>(0))?;
        let found = found.next().transpose()?;
        Ok(found.and_then(|limit| u64::try_from(limit).ok()))
    }

    /// Notes what the server of an account said it takes, `None` for no limit.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn set_size_limit(&mut self, account: AccountId, limit: Option<u64>) -> Result<()> {
        self.db.execute(
            "UPDATE accounts SET smtp_limit = ?2 WHERE id = ?1",
            params![account.0, number(limit.unwrap_or(0))],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use clove_core::compose::Draft;

    use crate::testing::{Scratch, inbox};

    #[test]
    fn the_files_of_a_draft_come_back_and_leave_with_it() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, _) = inbox(&mut store);
        let file = store.keep_file(r"C:\x\Plan.PDF", None, b"%PDF").unwrap();
        assert_eq!((file.name.as_str(), file.size), ("Plan.PDF", 4));
        assert_eq!(file.media_type, "application/pdf");
        let mut draft = Draft::new(account, "jo@example.org".to_owned());
        draft.files = vec![file.clone()];

        let id = store.save_draft(None, &draft, 1).unwrap().unwrap();
        store.sweep_files().unwrap();

        assert_eq!(store.draft(id).unwrap(), Some(draft));
        assert_eq!(
            store.drafts().unwrap()[0].draft.files,
            std::slice::from_ref(&file)
        );
        assert_eq!(store.file_content(&file).unwrap(), b"%PDF");

        store.discard_draft(id).unwrap();
        assert!(store.file_content(&file).is_err());
    }

    #[test]
    fn a_sweep_removes_what_no_draft_has() {
        let scratch = Scratch::new();
        let store = scratch.store();
        let file = store.keep_file("a.txt", None, b"a").unwrap();

        store.sweep_files().unwrap();

        assert!(store.file_content(&file).is_err());
    }

    #[test]
    fn what_a_server_takes_is_remembered() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, _) = inbox(&mut store);
        assert_eq!(store.size_limit(account).unwrap(), None);

        store.set_size_limit(account, Some(100)).unwrap();
        assert_eq!(store.size_limit(account).unwrap(), Some(100));
        store.set_size_limit(account, None).unwrap();
        assert_eq!(store.size_limit(account).unwrap(), None);
    }
}
