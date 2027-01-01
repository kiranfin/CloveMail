//! The tables, and how an older database becomes the current one.

use std::{fs, path::Path};

use rusqlite::{Connection, TransactionBehavior};

use crate::{Result, StoreError};

/// One entry per version of the database. Released entries are never changed, a new version
/// adds one.
pub(crate) const MIGRATIONS: &[&str] = &[
    "
CREATE TABLE accounts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    address TEXT NOT NULL,
    name TEXT NOT NULL,
    color INTEGER NOT NULL,
    symbol INTEGER NOT NULL,
    host TEXT NOT NULL,
    port INTEGER NOT NULL,
    tls INTEGER NOT NULL,
    user TEXT NOT NULL
);
CREATE TABLE folders (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    account INTEGER NOT NULL REFERENCES accounts ON DELETE CASCADE,
    role INTEGER NOT NULL,
    name TEXT NOT NULL,
    uidvalidity INTEGER NOT NULL DEFAULT 0,
    UNIQUE (account, role)
);
CREATE TABLE messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    folder INTEGER NOT NULL REFERENCES folders ON DELETE CASCADE,
    uid INTEGER NOT NULL,
    message_id TEXT,
    in_reply_to TEXT,
    sender_name TEXT NOT NULL,
    sender_address TEXT NOT NULL,
    recipients TEXT NOT NULL,
    copies TEXT NOT NULL,
    subject TEXT NOT NULL,
    received INTEGER NOT NULL,
    size INTEGER NOT NULL,
    seen INTEGER NOT NULL,
    flagged INTEGER NOT NULL,
    answered INTEGER NOT NULL,
    preview TEXT NOT NULL,
    UNIQUE (folder, uid)
);
CREATE INDEX messages_newest ON messages (received DESC, id DESC);
CREATE TABLE bodies (
    message INTEGER PRIMARY KEY REFERENCES messages ON DELETE CASCADE,
    text TEXT,
    html TEXT
);
CREATE TABLE attachments (
    message INTEGER NOT NULL REFERENCES messages ON DELETE CASCADE,
    name TEXT NOT NULL,
    media_type TEXT NOT NULL,
    size INTEGER NOT NULL,
    part INTEGER NOT NULL,
    PRIMARY KEY (message, part)
);
-- What still has to reach the server. Without a foreign key to the mail, which is gone
-- locally as soon as it is moved.
CREATE TABLE pending_actions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    folder INTEGER NOT NULL REFERENCES folders ON DELETE CASCADE,
    uid INTEGER NOT NULL,
    action INTEGER NOT NULL
);
CREATE INDEX pending_of ON pending_actions (folder, uid);
CREATE VIRTUAL TABLE search USING fts5 (
    sender, recipients, subject, attachments, body,
    tokenize = 'unicode61 remove_diacritics 2'
);
CREATE TRIGGER search_forgets AFTER DELETE ON messages BEGIN
    DELETE FROM search WHERE rowid = old.id;
END;
",
    "
CREATE TABLE pictures (
    message INTEGER NOT NULL REFERENCES messages ON DELETE CASCADE,
    cid TEXT NOT NULL,
    data BLOB NOT NULL,
    PRIMARY KEY (message, cid)
);
-- Contents saved before came without their pictures and are fetched again.
DELETE FROM bodies;
",
    include_str!("migrations/v3.sql"),
    include_str!("migrations/v4.sql"),
    include_str!("migrations/v5.sql"),
    include_str!("migrations/v6.sql"),
    include_str!("migrations/v7.sql"),
    include_str!("migrations/v8.sql"),
    include_str!("migrations/v9.sql"),
    include_str!("migrations/v10.sql"),
    include_str!("migrations/v11.sql"),
    include_str!("migrations/v12.sql"),
    include_str!("migrations/v13.sql"),
    include_str!("migrations/v14.sql"),
    include_str!("migrations/v15.sql"),
    include_str!("migrations/v16.sql"),
    include_str!("migrations/v17.sql"),
    include_str!("migrations/v18.sql"),
    include_str!("migrations/v19.sql"),
    include_str!("migrations/v20.sql"),
    include_str!("migrations/v21.sql"),
    include_str!("migrations/v22.sql"),
    include_str!("migrations/v23.sql"),
];

pub(crate) fn version(db: &Connection) -> Result<usize> {
    let version: i64 = db.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    usize::try_from(version).map_err(|_| StoreError::Damaged)
}

pub(crate) fn refuse_newer(version: usize, migrations: &[&str]) -> Result<()> {
    if version > migrations.len() {
        return Err(StoreError::Newer);
    }
    Ok(())
}

/// Copies an existing database beside itself, before anything in it is changed.
fn keep_copy(db: &Connection, path: &Path, version: usize) -> Result<()> {
    let mut name = path.as_os_str().to_owned();
    name.push(format!(".v{version}.bak"));
    let copy = Path::new(&name);
    // A copy left by an upgrade that failed is of the same version and is made anew.
    if copy.exists() {
        fs::remove_file(copy).map_err(StoreError::Copy)?;
    }
    db.execute("VACUUM INTO ?1", [copy.to_string_lossy()])?;
    Ok(())
}

/// Foreign keys are off during an upgrade, so that a table can be made anew without taking
/// what points at it along. What a migration deleted leaves its parts behind, which are
/// removed here. Every foreign key of this database deletes with its parent.
pub(crate) fn remove_orphans(db: &Connection) -> Result<()> {
    loop {
        let mut check = db.prepare("PRAGMA foreign_key_check")?;
        let found = check.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        let found: Vec<(String, i64)> = found.collect::<rusqlite::Result<_>>()?;
        if found.is_empty() {
            return Ok(());
        }
        for (table, row) in found {
            db.execute(&format!("DELETE FROM \"{table}\" WHERE rowid = ?1"), [row])?;
        }
    }
}

/// Brings the database from `version` to the last one, all or nothing.
pub(crate) fn upgrade(
    db: &mut Connection,
    path: &Path,
    version: usize,
    migrations: &[&str],
) -> Result<()> {
    if version == migrations.len() {
        return Ok(());
    }
    if version > 0 {
        keep_copy(db, path, version)?;
    }
    apply(db, migrations).map_err(|error| match error {
        // A migration that SQLite will not run must not pass for a damaged file.
        StoreError::Sqlite(error) => StoreError::Upgrade(error),
        other => other,
    })
}

fn apply(db: &mut Connection, migrations: &[&str]) -> Result<()> {
    // Takes the lock at once, and looks again: another connection may have been quicker.
    let change = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let now = version(&change)?;
    for migration in migrations.iter().skip(now) {
        change.execute_batch(migration)?;
    }
    remove_orphans(&change)?;
    let last = i64::try_from(migrations.len()).map_err(|_| StoreError::Damaged)?;
    change.pragma_update(None, "user_version", last)?;
    change.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use clove_core::mail::{MessageKey, SignIn};

    use super::*;
    use crate::{MailStore, testing::Scratch};

    #[test]
    fn a_new_database_is_made_and_opens_again() {
        let scratch = Scratch::new();
        drop(MailStore::open(&scratch.file()).unwrap());

        let store = MailStore::open(&scratch.file()).unwrap();

        assert_eq!(version(&store.db).unwrap(), MIGRATIONS.len());
    }

    #[test]
    fn an_upgrade_keeps_the_data_and_a_copy_of_before() {
        let scratch = Scratch::new();
        let mut store = MailStore::open(&scratch.file()).unwrap();
        store.add_account(&crate::testing::settings()).unwrap();
        drop(store);
        let mut longer = MIGRATIONS.to_vec();
        longer.push("ALTER TABLE accounts ADD extra TEXT;");

        let store = MailStore::open_as(&scratch.file(), &longer).unwrap();

        assert_eq!(version(&store.db).unwrap(), longer.len());
        assert_eq!(store.accounts().unwrap().len(), 1);
        let copy = format!("mail.db.v{}.bak", MIGRATIONS.len());
        let copy = Connection::open(scratch.folder.join(copy)).unwrap();
        assert_eq!(version(&copy).unwrap(), MIGRATIONS.len());
    }

    #[test]
    fn a_failed_upgrade_changes_nothing() {
        let scratch = Scratch::new();
        drop(MailStore::open(&scratch.file()).unwrap());
        let mut broken = MIGRATIONS.to_vec();
        broken.push("CREATE TABLE extra (a); nonsense;");

        let refused = MailStore::open_as(&scratch.file(), &broken);
        // Not taken for a damaged file, which would be made anew.
        assert!(matches!(refused, Err(StoreError::Upgrade(_))));

        let store = MailStore::open(&scratch.file()).unwrap();
        assert_eq!(version(&store.db).unwrap(), MIGRATIONS.len());
        assert!(store.db.prepare("SELECT * FROM extra").is_err());
    }

    #[test]
    fn contents_of_the_first_version_are_fetched_again_with_their_pictures() {
        let scratch = Scratch::new();
        let store = MailStore::open_as(&scratch.file(), &MIGRATIONS[..1]).unwrap();
        // Written in SQL, since saving today needs the tables of today.
        store
            .db
            .execute_batch(
                "INSERT INTO accounts VALUES (1, 'a@example.org', 'A', 0, 0, 'h', 993, 0, 'a');
                 INSERT INTO folders VALUES (1, 1, 0, 'INBOX', 0);
                 INSERT INTO messages VALUES (1, 1, 1, NULL, NULL, '', '', '', '', '', 1, 1,
                     0, 0, 0, '');
                 INSERT INTO bodies (message, text) VALUES (1, 'x');",
            )
            .unwrap();
        let key = MessageKey(1);
        drop(store);

        let store = MailStore::open(&scratch.file()).unwrap();

        assert_eq!(store.body(key).unwrap(), None);
        assert!(store.message(key).unwrap().is_some());
    }

    #[test]
    fn an_account_from_before_the_microsoft_login_uses_its_password() {
        let scratch = Scratch::new();
        let old = MailStore::open_as(&scratch.file(), &MIGRATIONS[..6]).unwrap();
        old.db
            .execute_batch(
                "INSERT INTO accounts (address, name, color, symbol, host, port, tls, user)
                 VALUES ('a@example.org', 'A', 0, 0, 'h', 993, 0, 'a');",
            )
            .unwrap();
        drop(old);

        let accounts = MailStore::open(&scratch.file()).unwrap().accounts();

        assert_eq!(accounts.unwrap()[0].settings.sign_in, SignIn::Password);
    }

    #[test]
    fn a_newer_database_is_not_touched() {
        let scratch = Scratch::new();
        let newer = Connection::open(scratch.file()).unwrap();
        newer.execute_batch("PRAGMA user_version = 99;").unwrap();
        drop(newer);
        let before = fs::read(scratch.file()).unwrap();

        let refused = MailStore::open(&scratch.file());

        assert!(matches!(refused, Err(StoreError::Newer)));
        assert_eq!(fs::read(scratch.file()).unwrap(), before);
    }

    #[test]
    fn a_damaged_database_is_reported_and_left_alone() {
        let scratch = Scratch::new();
        let rubbish = b"this is no database at all".repeat(100);
        fs::write(scratch.file(), &rubbish).unwrap();

        let refused = MailStore::open(&scratch.file());

        assert!(matches!(refused, Err(StoreError::Damaged)));
        assert_eq!(fs::read(scratch.file()).unwrap(), rubbish);
    }
}
