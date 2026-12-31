//! A database in a folder of its own for each test.

use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

use clove_core::mail::{
    AccountId, AccountSettings, AddressColor, AddressSymbol, EmailAddress, Envelope, Flags,
    FolderId, FolderRole, Mailbox, MessageKey, Server, SignIn, Tls,
};

use crate::{MailStore, NewMessage};

/// A folder below the system temp folder, removed when dropped.
pub(crate) struct Scratch {
    pub(crate) folder: PathBuf,
}

impl Scratch {
    pub(crate) fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("clove-db-{}-{number}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        Self { folder }
    }

    pub(crate) fn file(&self) -> PathBuf {
        self.folder.join("mail.db")
    }

    pub(crate) fn store(&self) -> MailStore {
        MailStore::open(&self.file()).unwrap()
    }
}

/// Saves one mail, as a batch of its own.
pub(crate) fn save(
    store: &mut MailStore,
    folder: FolderId,
    new: &NewMessage,
) -> Option<MessageKey> {
    let batch = std::slice::from_ref(new);
    store.save_messages(folder, batch).unwrap().remove(0)
}

/// An account with its inbox.
pub(crate) fn inbox(store: &mut MailStore) -> (AccountId, FolderId) {
    let account = store.add_account(&settings()).unwrap();
    let folder = store.folder(account, FolderRole::Inbox, "INBOX").unwrap();
    (account, folder.id)
}

pub(crate) fn count(store: &MailStore, table: &str) -> i64 {
    let sql = format!("SELECT count(*) FROM {table}");
    store.db.query_row(&sql, [], |row| row.get(0)).unwrap()
}

/// How many mails the full text index finds for a word.
pub(crate) fn hits(store: &MailStore, word: &str) -> i64 {
    let sql = "SELECT count(*) FROM search WHERE search MATCH ?1";
    store.db.query_row(sql, [word], |row| row.get(0)).unwrap()
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

pub(crate) fn settings() -> AccountSettings {
    AccountSettings {
        address: EmailAddress::parse("jo@example.org").unwrap(),
        name: "Privat".to_owned(),
        color: AddressColor::Moos,
        symbol: AddressSymbol::Club,
        server: Server {
            host: "imap.example.org".to_owned(),
            port: 993,
            tls: Tls::Direct,
        },
        user: "jo@example.org".to_owned(),
        sign_in: SignIn::Password,
    }
}

/// A mail received at the second of its number.
pub(crate) fn envelope(uid: u32, subject: &str) -> NewMessage {
    NewMessage {
        uid,
        envelope: Envelope {
            from: Mailbox::new("Max", "max@example.org"),
            subject: subject.to_owned(),
            received: i64::from(uid),
            size: 100,
            ..Envelope::default()
        },
        flags: Flags::default(),
        preview: String::new(),
    }
}

/// How SQLite goes about `sql`, one step per line. The database is the bundled one, so a
/// plan changes only with a new version of it or of the tables.
pub(crate) fn plan(store: &MailStore, sql: &str) -> String {
    let explain = format!("EXPLAIN QUERY PLAN {sql}");
    let mut query = store.db.prepare(&explain).unwrap();
    let mut rows = query.raw_query();
    let mut steps = Vec::new();
    while let Some(row) = rows.next().unwrap() {
        steps.push(row.get::<_, String>("detail").unwrap());
    }
    steps.join("\n")
}
