use clove_core::mail::{FolderRole, inbox_order};

use clove_core::mail::Message;

use super::*;
use crate::testing::{Scratch, count, envelope, inbox, save, settings};

/// The whole mails of the inbox, in the order of the list.
fn listed(store: &MailStore) -> Vec<Message> {
    let mails = store.inbox(i64::MAX).unwrap();
    let whole = mails.iter().map(|mail| store.message(mail.key).unwrap());
    whole.map(Option::unwrap).collect()
}

#[test]
fn a_mail_comes_back_with_everything_it_had() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, folder) = inbox(&mut store);
    let mut new = envelope(3, "Grüße 🎉");
    new.envelope.message_id = Some("<a@example.org>".to_owned());
    new.envelope.to = vec![
        Mailbox::new("Doe, Jo", "jo@example.org"),
        Mailbox::new("", "max@example.org"),
    ];
    new.flags.answered = true;
    new.preview = "Hello".to_owned();

    let key = save(&mut store, folder, &new).unwrap();

    let found = store.message(key).unwrap().unwrap();
    assert_eq!(
        (found.account, found.folder, found.uid),
        (account, folder, 3)
    );
    assert!(found.envelope == new.envelope && found.flags == new.flags);
    assert_eq!(found.preview, "Hello");
    assert!(!found.has_attachments);
}

#[test]
fn saving_the_same_number_again_updates_and_keeps_the_preview() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let mut new = envelope(1, "Zebra");
    new.preview = "first words".to_owned();
    let first = save(&mut store, folder, &new);

    new.preview.clear();
    new.flags.seen = true;
    let second = save(&mut store, folder, &new);

    assert_eq!(first, second);
    let mails = listed(&store);
    assert_eq!(mails.len(), 1);
    assert!(mails[0].flags.seen && mails[0].preview == "first words");
}

#[test]
fn the_inbox_bundles_all_accounts_newest_first() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (one, first) = inbox(&mut store);
    let two = store.add_account(&settings()).unwrap();
    let second = store.folder(two, FolderRole::Inbox, "INBOX").unwrap().id;
    let trash = store.folder(two, FolderRole::Trash, "Trash").unwrap().id;
    for (folder, uid) in [(first, 1), (second, 3), (first, 2), (trash, 9)] {
        save(&mut store, folder, &envelope(uid, "x"));
    }

    let all = listed(&store);

    assert_eq!(all.iter().map(|m| m.uid).collect::<Vec<_>>(), [3, 2, 1]);
    assert!(all.is_sorted_by(|a, b| inbox_order(a, b).is_le()));
    let rows = store.inbox(i64::MAX).unwrap();
    assert_eq!(rows.iter().filter(|mail| mail.account == one).count(), 2);
    assert!(rows[0].from.name() == "Max" && rows[0].subject == "x");
    assert_eq!(store.unread(i64::MAX).unwrap(), [(one, 2), (two, 1)]);
}

#[test]
fn mails_that_are_gone_on_the_server_are_forgotten() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    for uid in [1, 2, 3] {
        save(&mut store, folder, &envelope(uid, "x"));
    }

    store.remove_messages(folder, &[1, 3, 99]).unwrap();

    assert_eq!(store.uids(folder).unwrap(), [2]);
    assert_eq!(count(&store, "search"), 1);
}

#[test]
fn a_batch_gives_a_key_for_each_mail() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let batch = [envelope(1, "a"), envelope(2, "b")];

    let keys = store.save_messages(folder, &batch).unwrap();

    assert_eq!(keys.iter().flatten().count(), 2);
    assert_eq!(store.uids(folder).unwrap(), [1, 2]);
}
