use clove_core::{
    mail::{AccountId, Attachment, Body, Flags, FolderId, FolderRole, Mailbox, MessageKey},
    search::SearchQuery,
};

use crate::{
    MailStore, NewMessage,
    testing::{Scratch, envelope, inbox, save},
};

fn found(store: &MailStore, typed: &str) -> Vec<MessageKey> {
    let results = store.search(&SearchQuery::parse(typed), 100).unwrap();
    assert_eq!(results.total, results.mails.len());
    results.mails.iter().map(|found| found.mail.key).collect()
}

fn folder(store: &mut MailStore, account: AccountId, role: FolderRole, name: &str) -> FolderId {
    store.folder(account, role, name).unwrap().id
}

/// A mail from Anna to Jo about tickets, with a file and a text.
fn tickets(store: &mut MailStore, folder: FolderId) -> MessageKey {
    let mut new = envelope(1, "Deine Fahrkarten nach Verona");
    new.envelope.from = Mailbox::new("Anna Keller", "anna@reise.example");
    new.envelope.to = vec![Mailbox::new("Jo", "jo@example.org")];
    let key = save(store, folder, &new).unwrap();
    let body = Body {
        text: Some("Der Zug fährt über München.".to_owned()),
        ..Body::default()
    };
    let file = Attachment {
        name: "ticket.pdf".to_owned(),
        media_type: "application/pdf".to_owned(),
        size: 1,
        part: 2,
    };
    store.save_body(key, &body, &[file], "").unwrap();
    key
}

#[test]
fn words_are_found_by_their_beginning_whatever_the_accents() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, inbox) = inbox(&mut store);
    let key = tickets(&mut store, inbox);

    for typed in [
        "veron",
        "munchen",
        "MÜNCH",
        "ticket.pdf",
        "anna@reise",
        "zug anna",
    ] {
        assert_eq!(found(&store, typed), [key], "{typed}");
    }
    // Only beginnings, not the middle of a word.
    assert_eq!(found(&store, "karten"), []);
    assert_eq!(found(&store, "zug berta"), []);
}

#[test]
fn a_filter_looks_only_where_it_says() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, inbox) = inbox(&mut store);
    let key = tickets(&mut store, inbox);

    for typed in [
        "von:anna",
        "an:jo",
        "betreff:verona",
        "hat:anhang",
        "ist:ungelesen",
    ] {
        assert_eq!(found(&store, typed), [key], "{typed}");
    }
    for typed in ["von:jo", "an:anna", "betreff:zug"] {
        assert_eq!(found(&store, typed), [], "{typed}");
    }
}

#[test]
fn flags_files_and_days_narrow_the_search() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, inbox) = inbox(&mut store);
    // 15 January and 15 March 2026, far enough from any border in every time zone.
    let mut old = envelope(1, "Zebra");
    old.envelope.received = 1_768_478_400;
    old.flags = Flags {
        seen: true,
        ..Flags::default()
    };
    let mut new = envelope(2, "Zebra");
    new.envelope.received = 1_773_576_000;
    let old = save(&mut store, inbox, &old).unwrap();
    let new = save(&mut store, inbox, &new).unwrap();

    assert_eq!(found(&store, "zebra"), [new, old]);
    assert_eq!(found(&store, "zebra ist:ungelesen"), [new]);
    assert_eq!(found(&store, "zebra hat:anhang"), []);
    assert_eq!(found(&store, "nach:2026-02"), [new]);
    assert_eq!(found(&store, "vor:2026-02"), [old]);
    assert_eq!(found(&store, "nach:2026-01 vor:2026-04"), [new, old]);
}

#[test]
fn a_folder_is_picked_by_its_name_or_its_use() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, inbox) = inbox(&mut store);
    let sent = folder(&mut store, account, FolderRole::Sent, "Sent");
    let here = save(&mut store, inbox, &envelope(1, "Zebra")).unwrap();
    let there = save(&mut store, sent, &envelope(2, "Zebra")).unwrap();

    assert_eq!(found(&store, "ordner:eingang"), [here]);
    assert_eq!(found(&store, "zebra ordner:gesendet"), [there]);
    assert_eq!(found(&store, "zebra ordner:nirgends"), []);
}

fn copy(uid: u32, id: &str) -> NewMessage {
    let mut new = envelope(uid, "Zebra");
    new.envelope.message_id = Some(id.to_owned());
    new.envelope.received = 50;
    new
}

#[test]
fn a_mail_in_several_folders_is_listed_once() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, inbox) = inbox(&mut store);
    let trash = folder(&mut store, account, FolderRole::Trash, "Trash");
    let archive = folder(&mut store, account, FolderRole::Archive, "Archive");
    save(&mut store, trash, &copy(1, "a@x"));
    let kept = save(&mut store, inbox, &copy(2, "a@x")).unwrap();
    save(&mut store, archive, &copy(3, "a@x"));

    assert_eq!(found(&store, "zebra"), [kept]);
}

#[test]
fn a_copied_message_id_hides_no_other_mail() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, inbox) = inbox(&mut store);
    save(&mut store, inbox, &copy(1, "a@x"));
    let mut forged = copy(2, "a@x");
    forged.envelope.received = 60;
    save(&mut store, inbox, &forged);
    save(&mut store, inbox, &envelope(3, "Zebra"));
    save(&mut store, inbox, &envelope(4, "Zebra"));

    assert_eq!(found(&store, "zebra").len(), 4);
}

#[test]
fn only_the_newest_are_read_and_all_are_counted() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, inbox) = inbox(&mut store);
    for uid in 1..=5 {
        save(&mut store, inbox, &envelope(uid, "Zebra"));
    }

    let results = store.search(&SearchQuery::parse("zebra"), 2).unwrap();

    let newest: Vec<_> = results.mails.iter().map(|m| m.mail.received).collect();
    assert_eq!((newest, results.total), (vec![5, 4], 5));
}

#[test]
fn nothing_typed_finds_nothing_and_no_input_breaks_the_index() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, inbox) = inbox(&mut store);
    save(&mut store, inbox, &envelope(1, "Zebra"));

    assert_eq!(found(&store, ""), []);
    let long = "zebra ".repeat(5000);
    for typed in [
        "\"",
        "(",
        "a AND",
        "NOT",
        "NEAR(a, 2)",
        "^a",
        "a*",
        "{sender}:x",
        "a + b",
        "-a",
        "von:\"a",
        "\0'; DROP TABLE messages; --",
        "𝔷𝔢𝔟𝔯𝔞",
        &long,
    ] {
        store.search(&SearchQuery::parse(typed), 10).unwrap();
    }
    assert_eq!(found(&store, "zebra").len(), 1);
}
