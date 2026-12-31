//! The user's word, moving what arrives and learning from what is there.

use clove_core::{
    mail::{Action, FolderRole, Mailbox},
    spam::Tally,
};

use crate::{
    Applied, MailStore, NewMessage,
    testing::{Scratch, envelope, inbox, save},
};

fn mail(uid: u32, subject: &str) -> NewMessage {
    let mut new = envelope(uid, subject);
    let sender = format!("{subject}@{subject}.example");
    new.envelope.from = Mailbox::new("", &sender);
    new.envelope.message_id = Some(format!("{uid}@x"));
    new
}

#[test]
fn saying_spam_marks_and_moves_and_taking_it_back_forgets() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, inbox) = inbox(&mut store);
    let spam = store.folder(account, FolderRole::Spam, "Junk").unwrap().id;
    let key = save(&mut store, inbox, &mail(1, "lotto")).unwrap();

    let applied = store.say_spam(key, true).unwrap();

    assert_eq!(applied, Applied::Moved { from: inbox });
    assert!(store.folder_mails(spam).unwrap()[0].spam);
    assert_eq!(store.learned().unwrap(), Tally { spam: 1, good: 0 });

    store.unsay_spam(key).unwrap();
    store.apply(key, Action::MoveTo(inbox)).unwrap();

    assert!(!store.inbox(i64::MAX).unwrap()[0].spam);
    assert_eq!(store.learned().unwrap(), Tally::default());
}

#[test]
fn saying_no_spam_brings_a_mail_back_and_moves_no_other() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, inbox) = inbox(&mut store);
    let spam = store.folder(account, FolderRole::Spam, "Junk").unwrap().id;
    let lost = save(&mut store, spam, &mail(1, "angebot")).unwrap();
    let here = save(&mut store, inbox, &mail(2, "brief")).unwrap();

    assert_eq!(store.say_spam(here, false).unwrap(), Applied::Unchanged);
    let applied = store.say_spam(lost, false).unwrap();

    assert_eq!(applied, Applied::Moved { from: spam });
    assert_eq!(store.inbox(i64::MAX).unwrap().len(), 2);
}

#[test]
fn without_a_spam_folder_a_mail_is_only_marked() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, inbox) = inbox(&mut store);
    let key = save(&mut store, inbox, &mail(1, "lotto")).unwrap();

    assert_eq!(store.say_spam(key, true).unwrap(), Applied::Unchanged);

    assert!(store.inbox(i64::MAX).unwrap()[0].spam);
}

/// Thirty of each kind, and a new mail that is surely spam.
fn taught(store: &mut MailStore) -> (clove_core::mail::AccountId, clove_core::mail::MessageKey) {
    let (account, inbox) = inbox(store);
    store.folder(account, FolderRole::Spam, "Junk").unwrap();
    for number in 0..30 {
        for (uid, subject) in [(100 + number, "lotto"), (200 + number, "protokoll")] {
            let key = save(store, inbox, &mail(uid, subject)).unwrap();
            store.learn(key, subject == "lotto").unwrap();
        }
    }
    let new = save(store, inbox, &mail(500, "lotto")).unwrap();
    store.judge(new).unwrap();
    (account, new)
}

#[test]
fn sure_spam_moves_only_where_the_address_wants_it() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, new) = taught(&mut store);

    assert!(!store.file_spam(new).unwrap());
    store.set_moves_spam(account, true).unwrap();

    assert!(store.moves_spam(account).unwrap());
    assert!(store.file_spam(new).unwrap());
}

#[test]
fn forgetting_everything_takes_the_marks_away() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, new) = taught(&mut store);

    store.forget_learned(None).unwrap();

    assert_eq!(store.spam_score(new).unwrap(), None);
    assert_eq!(store.learned().unwrap(), Tally::default());
}

#[test]
fn learning_from_what_is_there_takes_spam_folders_and_answered_mails_once() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, inbox) = inbox(&mut store);
    let spam = store.folder(account, FolderRole::Spam, "Junk").unwrap().id;
    save(&mut store, spam, &mail(1, "lotto"));
    save(&mut store, inbox, &mail(2, "offen"));
    let mut answered = mail(3, "brief");
    answered.flags.answered = true;
    save(&mut store, inbox, &answered);
    let said = save(&mut store, spam, &mail(4, "doch")).unwrap();
    store.learn(said, false).unwrap();

    assert_eq!(store.learn_existing().unwrap(), Tally { spam: 1, good: 1 });
    assert_eq!(store.learn_existing().unwrap(), Tally::default());
    assert_eq!(store.learned().unwrap(), Tally { spam: 1, good: 2 });
}
