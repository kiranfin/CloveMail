use std::io::{Seek as _, SeekFrom, Write as _};

use clove_core::compose::Draft;

use super::*;
use crate::testing::{Scratch, count, inbox};

/// Overwrites the first page of a table with rubbish.
fn damage(database: &Path, table: &str) {
    let db = Connection::open(database).unwrap();
    let sql = "SELECT rootpage FROM sqlite_master WHERE name = ?1";
    let page: i64 = db.query_row(sql, [table], |row| row.get(0)).unwrap();
    let size: i64 = db
        .query_row("PRAGMA page_size", [], |row| row.get(0))
        .unwrap();
    drop(db);
    let (page, size) = (page.cast_unsigned(), size.cast_unsigned());
    let mut file = fs::OpenOptions::new().write(true).open(database).unwrap();
    file.seek(SeekFrom::Start((page - 1) * size)).unwrap();
    let rubbish = vec![0xAA; usize::try_from(size).unwrap()];
    file.write_all(&rubbish).unwrap();
}

/// A database with an address, a draft and a mail in its inbox.
fn filled(scratch: &Scratch) {
    let mut store = scratch.store();
    let (account, folder) = inbox(&mut store);
    let mut draft = Draft::new(account, "jo@example.org".to_owned());
    draft.subject = "Unfertig".to_owned();
    let id = store.save_draft(None, &draft, 1).unwrap().unwrap();
    store.queue(id, "<a@x>", b"mail", 100).unwrap();
    store
        .db
        .execute(
            "INSERT INTO messages (folder, uid, sender_name, sender_address, recipients,
                 copies, subject, received, size, seen, flagged, answered, preview)
             VALUES (?1, 1, '', '', '', '', 'Alt', 1, 1, 0, 0, 0, '')",
            [folder.0],
        )
        .unwrap();
}

#[test]
fn a_damaged_database_is_made_anew_with_what_only_this_pc_has() {
    let scratch = Scratch::new();
    filled(&scratch);
    damage(&scratch.file(), "messages");
    assert!(is_damaged(&scratch.file()));

    ask_rebuild(&scratch.file()).unwrap();
    rebuild_if_asked(&scratch.file()).unwrap();

    assert!(!is_damaged(&scratch.file()));
    let store = scratch.store();
    assert_eq!(store.accounts().unwrap().len(), 1);
    assert_eq!(count(&store, "drafts"), 1);
    assert_eq!(count(&store, "outbox"), 1, "the waiting mail");
    assert_eq!(count(&store, "folders"), 1);
    assert_eq!(count(&store, "messages"), 0, "fetched again");
    assert!(scratch.folder.join("mail.db.damaged").exists());
    assert!(!scratch.folder.join("mail.db.rebuild").exists());
}

#[test]
fn a_file_that_is_no_database_at_all_gives_an_empty_one() {
    let scratch = Scratch::new();
    fs::write(scratch.file(), b"rubbish".repeat(1000)).unwrap();

    ask_rebuild(&scratch.file()).unwrap();
    rebuild_if_asked(&scratch.file()).unwrap();

    assert_eq!(scratch.store().accounts().unwrap().len(), 0);
}

#[test]
fn a_rebuild_that_was_cut_off_is_finished_at_the_next_start() {
    let scratch = Scratch::new();
    filled(&scratch);
    // Killed after the old file was set aside.
    fs::rename(scratch.file(), scratch.folder.join("mail.db.new")).unwrap();
    ask_rebuild(&scratch.file()).unwrap();

    rebuild_if_asked(&scratch.file()).unwrap();

    assert_eq!(scratch.store().accounts().unwrap().len(), 1);
}

#[test]
fn without_being_asked_nothing_is_touched() {
    let scratch = Scratch::new();
    fs::write(scratch.file(), b"rubbish".repeat(1000)).unwrap();

    rebuild_if_asked(&scratch.file()).unwrap();

    assert_eq!(fs::read(scratch.file()).unwrap(), b"rubbish".repeat(1000));
}

#[test]
fn every_table_is_either_kept_or_comes_from_the_server() {
    // Mails and what was read of them, and what still pointed at a mail.
    const FETCHED: &[&str] = &[
        "messages",
        "bodies",
        "attachments",
        "pictures",
        "pending_actions",
    ];
    let scratch = Scratch::new();
    let store = scratch.store();
    let sql = "SELECT name FROM sqlite_master WHERE type = 'table'
               AND name NOT LIKE 'search%' AND name NOT LIKE 'sqlite_%'";
    let mut query = store.db.prepare(sql).unwrap();
    let names = query.query_map([], |row| row.get::<_, String>(0)).unwrap();

    for name in names {
        let name = name.unwrap();
        let name = name.as_str();
        assert!(KEPT.contains(&name) || FETCHED.contains(&name), "{name}");
    }
}
