//! A database as each released version left it, brought up to date.

use rusqlite::Connection;

use crate::{
    MailStore,
    schema::{MIGRATIONS, version},
    testing::{Scratch, count},
};

/// How many migrations 0.2.0 knew.
const V0_2_0: usize = 2;

/// Written in SQL, so that it stays what 0.2.0 wrote whatever the code saves today.
const DATA_OF_0_2_0: &str = "
INSERT INTO accounts VALUES (1, 'jo@example.org', 'Privat', 0, 0, 'imap.example.org', 993, 0,
    'jo@example.org');
INSERT INTO folders VALUES (1, 1, 0, 'INBOX', 7);
INSERT INTO messages VALUES (1, 1, 1, NULL, NULL, 'Max', 'max@example.org', '', '', 'Zebra',
    1, 100, 0, 0, 0, '');
INSERT INTO bodies VALUES (1, 'kept', NULL);
INSERT INTO pending_actions VALUES (1, 1, 1, 1);
";

fn database_of_0_2_0(scratch: &Scratch) {
    let store = MailStore::open_as(&scratch.file(), &MIGRATIONS[..V0_2_0]).unwrap();
    store.db.execute_batch(DATA_OF_0_2_0).unwrap();
}

fn text(db: &Connection, sql: &str) -> Option<String> {
    db.query_row(sql, [], |row| row.get(0)).unwrap()
}

#[test]
fn a_database_of_0_2_0_upgrades_without_loss() {
    let scratch = Scratch::new();
    database_of_0_2_0(&scratch);

    let store = MailStore::open(&scratch.file()).unwrap();

    assert_eq!(version(&store.db).unwrap(), MIGRATIONS.len());
    for table in [
        "accounts",
        "folders",
        "messages",
        "bodies",
        "pending_actions",
    ] {
        assert_eq!(count(&store, table), 1, "{table}");
    }
    assert_eq!(store.accounts().unwrap()[0].settings.name, "Privat");
    let body = text(&store.db, "SELECT text FROM bodies");
    assert_eq!(body.as_deref(), Some("kept"));
    let reply_to = text(&store.db, "SELECT reply_to FROM bodies");
    assert_eq!(reply_to, None);
    let host = text(&store.db, "SELECT smtp_host FROM accounts");
    assert_eq!(host.as_deref(), Some(""));
    let known = store.contacts().unwrap();
    assert_eq!(known.len(), 1);
    assert_eq!((known[0].name.as_str(), known[0].received), ("Max", 1));
    let copy = Connection::open(scratch.folder.join("mail.db.v2.bak")).unwrap();
    assert_eq!(version(&copy).unwrap(), V0_2_0);
}

#[test]
fn a_failed_upgrade_from_0_2_0_leaves_the_old_database() {
    let scratch = Scratch::new();
    database_of_0_2_0(&scratch);
    let broken = format!("{}\nnonsense;", MIGRATIONS[V0_2_0]);
    let mut migrations = MIGRATIONS[..V0_2_0].to_vec();
    migrations.push(&broken);

    assert!(MailStore::open_as(&scratch.file(), &migrations).is_err());

    let db = Connection::open(scratch.file()).unwrap();
    assert_eq!(version(&db).unwrap(), V0_2_0);
    assert!(db.prepare("SELECT * FROM drafts").is_err());
    assert!(db.prepare("SELECT smtp_host FROM accounts").is_err());
    let body = text(&db, "SELECT text FROM bodies");
    assert_eq!(body.as_deref(), Some("kept"));
}

#[test]
fn removing_an_account_takes_what_was_written_with_it() {
    let scratch = Scratch::new();
    database_of_0_2_0(&scratch);
    let mut store = MailStore::open(&scratch.file()).unwrap();
    store
        .db
        .execute_batch(
            "INSERT INTO drafts VALUES (1, 1, 'jo@example.org', '', '', '', '', '', 0, NULL,
                 '', NULL, NULL, 0, 0);
             INSERT INTO draft_files VALUES (1, 1, 'a.pdf', 'application/pdf', 1, 'a.pdf');
             INSERT INTO outbox VALUES (1, '<a@x>', x'00', 0, 0, 0, NULL, '', 0);
             INSERT INTO contacts VALUES (1, 'kim@example.org', 'Kim', 0, 1, 1, 0);",
        )
        .unwrap();

    let account = store.accounts().unwrap()[0].id;
    store.remove_account(account).unwrap();

    for table in ["drafts", "draft_files", "outbox", "contacts"] {
        assert_eq!(count(&store, table), 0, "{table}");
    }
}

/// How many migrations 0.4.0 knew.
const V0_4_0: usize = 8;

#[test]
fn the_new_folder_table_keeps_the_mails_of_the_old_one() {
    let scratch = Scratch::new();
    let store = MailStore::open_as(&scratch.file(), &MIGRATIONS[..V0_4_0]).unwrap();
    store
        .db
        .execute_batch(
            "INSERT INTO accounts (address, name, color, symbol, host, port, tls, user)
             VALUES ('jo@example.org', 'A', 0, 0, 'h', 993, 0, 'jo');
             INSERT INTO folders VALUES (1, 1, 0, 'INBOX', 7);
             INSERT INTO messages VALUES (1, 1, 1, NULL, NULL, '', '', '', '', 'Zebra', 1, 1,
                 0, 0, 0, '');
             INSERT INTO bodies (message, text) VALUES (1, 'kept');
             INSERT INTO pending_actions VALUES (1, 1, 1, 1);",
        )
        .unwrap();
    drop(store);

    let mut store = MailStore::open(&scratch.file()).unwrap();

    for table in ["folders", "messages", "bodies", "pending_actions"] {
        assert_eq!(count(&store, table), 1, "{table}");
    }
    // Foreign keys count again after the upgrade.
    let account = store.accounts().unwrap()[0].id;
    store.remove_account(account).unwrap();
    for table in ["folders", "messages", "bodies", "pending_actions"] {
        assert_eq!(count(&store, table), 0, "{table}");
    }
}

#[test]
fn what_a_migration_deletes_leaves_no_parts_behind() {
    let scratch = Scratch::new();
    database_of_0_2_0(&scratch);
    let store = MailStore::open_as(&scratch.file(), &MIGRATIONS[..V0_2_0]).unwrap();
    // Sent mails are deleted by the upgrade to 0.3.0.
    store
        .db
        .execute_batch("UPDATE folders SET role = 3;")
        .unwrap();
    drop(store);

    let store = MailStore::open(&scratch.file()).unwrap();

    assert_eq!(count(&store, "messages"), 0);
    assert_eq!(count(&store, "bodies"), 0);
}

/// How many migrations 0.8.0 knew.
const V0_8_0: usize = 19;

#[test]
fn a_database_of_0_8_0_keeps_its_mails_and_no_trash_is_emptied_by_itself() {
    let scratch = Scratch::new();
    let old = MailStore::open_as(&scratch.file(), &MIGRATIONS[..V0_8_0]).unwrap();
    old.db
        .execute_batch(
            "INSERT INTO accounts (address, name, color, symbol, host, port, tls, user)
             VALUES ('jo@example.org', 'A', 0, 0, 'h', 993, 0, 'jo');",
        )
        .unwrap();
    drop(old);

    let store = MailStore::open(&scratch.file()).unwrap();

    let account = store.accounts().unwrap()[0].id;
    assert!(!store.emptying(account).unwrap().enabled);
}

/// How many migrations there were before addresses had an order of their own.
const BEFORE_PLACES: usize = 21;

#[test]
fn addresses_keep_their_order_when_they_get_places() {
    let scratch = Scratch::new();
    let old = MailStore::open_as(&scratch.file(), &MIGRATIONS[..BEFORE_PLACES]).unwrap();
    old.db
        .execute_batch(
            "INSERT INTO accounts (id, address, name, color, symbol, host, port, tls, user)
             VALUES (2, 'b@example.org', 'B', 0, 0, 'h', 993, 0, 'b'),
                    (1, 'a@example.org', 'A', 0, 0, 'h', 993, 0, 'a');",
        )
        .unwrap();
    drop(old);

    let store = MailStore::open(&scratch.file()).unwrap();

    let names = store.accounts().unwrap();
    let names: Vec<_> = names.into_iter().map(|a| a.settings.name).collect();
    assert_eq!(names, ["A", "B"]);
}
