//! Learning, taking back and judging.

use clove_core::mail::{Checks, FolderId, FolderRole, Mailbox};

use super::*;
use crate::{
    NewMessage,
    testing::{Scratch, count, envelope, inbox, save},
};

fn mail(uid: u32, sender: &str, subject: &str) -> NewMessage {
    let mut new = envelope(uid, subject);
    new.envelope.from = Mailbox::new("", sender);
    new.envelope.message_id = Some(format!("{uid}@x"));
    new
}

/// Every word with its counts.
fn counts(store: &MailStore) -> Vec<(String, u32, u32)> {
    let sql = "SELECT word, spam, good FROM spam_words ORDER BY word";
    let mut query = store.db.prepare(sql).unwrap();
    let found = query.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)));
    found.unwrap().collect::<rusqlite::Result<_>>().unwrap()
}

/// Thirty of each kind.
fn taught(store: &mut MailStore, folder: FolderId) {
    for number in 0..30 {
        let spam = mail(100 + number, "win@prizes.example", "Gewinn Lotto sofort");
        let key = save(store, folder, &spam).unwrap();
        store.learn(key, true).unwrap();
        let good = mail(200 + number, "kim@example.org", "Protokoll der Sitzung");
        let key = save(store, folder, &good).unwrap();
        store.learn(key, false).unwrap();
    }
}

#[test]
fn learning_and_taking_back_leaves_the_numbers_as_before() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let first = save(&mut store, folder, &mail(1, "a@one.example", "alpha beta")).unwrap();
    let second = save(&mut store, folder, &mail(2, "b@two.example", "beta gamma")).unwrap();
    store.learn(first, true).unwrap();
    let before = counts(&store);

    store.learn(second, false).unwrap();
    assert_ne!(counts(&store), before);
    store.unlearn(second).unwrap();

    assert_eq!(counts(&store), before);
    store.unlearn(first).unwrap();
    assert_eq!(count(&store, "spam_words"), 0);
    assert_eq!(count(&store, "spam_learned"), 0);
}

#[test]
fn the_other_answer_replaces_the_first_and_saying_it_twice_counts_once() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let key = save(&mut store, folder, &mail(1, "a@one.example", "alpha")).unwrap();

    store.learn(key, true).unwrap();
    store.learn(key, true).unwrap();
    assert!(counts(&store).iter().all(|word| (word.1, word.2) == (1, 0)));
    store.learn(key, false).unwrap();

    assert!(counts(&store).iter().all(|word| (word.1, word.2) == (0, 1)));
    assert_eq!(count(&store, "spam_learned"), 1);
}

#[test]
fn what_was_learned_is_taken_back_even_if_the_content_changed_since() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let key = save(&mut store, folder, &mail(1, "a@one.example", "alpha")).unwrap();
    store.learn(key, true).unwrap();
    let body = clove_core::mail::Body {
        text: Some("words that came later".to_owned()),
        ..Default::default()
    };
    store.save_body(key, &body, &[], "").unwrap();

    store.unlearn(key).unwrap();

    assert_eq!(count(&store, "spam_words"), 0);
}

#[test]
fn a_copy_of_a_learned_mail_in_another_folder_is_the_same_mail() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, folder) = inbox(&mut store);
    let spam = store.folder(account, FolderRole::Spam, "Spam").unwrap().id;
    let new = mail(1, "a@one.example", "alpha");
    let key = save(&mut store, folder, &new).unwrap();
    store.learn(key, true).unwrap();
    store.remove_messages(folder, &[1]).unwrap();
    let copy = save(&mut store, spam, &new).unwrap();

    store.learn(copy, false).unwrap();

    assert_eq!(count(&store, "spam_learned"), 1);
    assert!(counts(&store).iter().all(|word| (word.1, word.2) == (0, 1)));
}

#[test]
fn a_mail_like_the_learned_spam_scores_high_and_others_low() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let early = save(&mut store, folder, &mail(1, "win@prizes.example", "Gewinn")).unwrap();
    assert_eq!(store.judge(early).unwrap(), None);
    assert!(!store.spam_ready().unwrap());
    taught(&mut store, folder);
    assert!(store.spam_ready().unwrap());
    let spam = mail(2, "new@prizes.example", "Gewinn Lotto");
    let spam = save(&mut store, folder, &spam).unwrap();
    let good = mail(3, "lee@example.org", "Sitzung Protokoll");
    let good = save(&mut store, folder, &good).unwrap();

    let high = store.judge(spam).unwrap().unwrap();
    let low = store.judge(good).unwrap().unwrap();

    assert!(high > 0.99 && low < 0.01, "{high} {low}");
    assert_eq!(store.spam_score(spam).unwrap(), Some(high));
}

#[test]
fn someone_written_to_is_not_spam_unless_the_sender_is_forged() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, folder) = inbox(&mut store);
    taught(&mut store, folder);
    let sent = store.folder(account, FolderRole::Sent, "Sent").unwrap().id;
    let mut out = envelope(1, "Hallo");
    out.envelope.to = vec![Mailbox::new("", "win@prizes.example")];
    save(&mut store, sent, &out);
    let mut new = mail(2, "win@prizes.example", "Gewinn Lotto sofort");
    let known = save(&mut store, folder, &new).unwrap();
    new.uid = 3;
    new.envelope.checks = Checks::Forged;
    new.envelope.message_id = None;
    let forged = save(&mut store, folder, &new).unwrap();

    assert_eq!(store.judge(known).unwrap(), Some(0.0));
    assert!(store.judge(forged).unwrap().unwrap() > 0.9);
    let kept = store.message(forged).unwrap().unwrap();
    assert_eq!(kept.envelope.checks, Checks::Forged);
}

#[test]
fn what_was_learned_stays_with_a_removed_address_until_it_is_forgotten() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, folder) = inbox(&mut store);
    let (other, second) = inbox(&mut store);
    let one = save(&mut store, folder, &mail(1, "a@one.example", "alpha")).unwrap();
    let two = save(&mut store, second, &mail(2, "b@two.example", "beta")).unwrap();
    store.learn(one, true).unwrap();
    store.learn(two, true).unwrap();

    store.remove_account(account).unwrap();
    assert_eq!(count(&store, "spam_learned"), 2);
    store.forget_learned(Some(account)).unwrap();

    let words: Vec<_> = counts(&store).into_iter().map(|word| word.0).collect();
    assert_eq!(words, ["from:two.example", "subject:beta"]);
    store.learn(two, true).unwrap();
    store.forget_learned(None).unwrap();
    assert_eq!(count(&store, "spam_words"), 0);
    assert_eq!(count(&store, "spam_learned"), 0);
    assert!(store.accounts().unwrap().iter().any(|a| a.id == other));
}
