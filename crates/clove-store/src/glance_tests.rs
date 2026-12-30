use std::time::Duration;

use clove_core::mail::{Body, Checks, FolderRole, MessageKey};
use jiff::tz::TimeZone;

use crate::{
    MailStore,
    testing::{Scratch, envelope, inbox, save},
};

const DUE: &str = "Bitte überweisen Sie den Betrag von 184,90 EUR bis zum 6. März.";

/// Gives the mail a text that is long enough and has one sentence that matters.
fn write_long(store: &mut MailStore, key: MessageKey) {
    let filler = "Wir berichten hier, was uns in der Werkstatt bewegt und was wir gebaut haben. ";
    let body = Body {
        text: Some(format!("{}\n\n{DUE}", filler.repeat(6))),
        ..Body::default()
    };
    store.save_body(key, &body, &[], "").unwrap();
}

/// The sentence a line of the start page gets for a long, starred mail that `change` touched.
fn sentence(change: impl Fn(&mut crate::NewMessage)) -> Option<String> {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let mut mail = envelope(1, "Abrechnung");
    mail.flags.flagged = true;
    change(&mut mail);
    let key = save(&mut store, folder, &mail).unwrap();
    write_long(&mut store, key);
    first_task(&mut store)
}

fn first_task(store: &mut MailStore) -> Option<String> {
    store
        .judge_waiting(&TimeZone::UTC, Duration::from_secs(10))
        .unwrap();
    let mut today = store.today(0, &TimeZone::UTC).unwrap();
    today.tasks.remove(0).sentence
}

#[test]
fn a_line_of_the_start_page_gets_the_sentence_that_matters() {
    assert_eq!(sentence(|_| ()).as_deref(), Some(DUE));
}

#[test]
fn a_line_stays_silent_about_a_forged_sender_and_a_newsletter() {
    assert_eq!(sentence(|mail| mail.envelope.checks = Checks::Forged), None);
    assert_eq!(sentence(|mail| mail.envelope.bulk = true), None);
}

#[test]
fn a_mail_of_the_inbox_may_get_sentences_until_a_code_is_found_in_it() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let key = save(&mut store, folder, &envelope(1, "Hallo")).unwrap();
    assert!(!store.without_glance(key).unwrap());

    store
        .db
        .execute("UPDATE messages SET code = '123456'", [])
        .unwrap();

    assert!(store.without_glance(key).unwrap());
}

#[test]
fn own_mails_get_no_sentences() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, _) = inbox(&mut store);
    for (uid, role) in [(1, FolderRole::Sent), (2, FolderRole::Drafts)] {
        let folder = store.folder(account, role, &format!("own{uid}")).unwrap();
        let key = save(&mut store, folder.id, &envelope(uid, "Hallo")).unwrap();
        assert!(store.without_glance(key).unwrap(), "{role:?}");
    }
}

#[test]
fn a_mail_the_filter_marks_keeps_no_sentence_even_when_it_is_starred() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let mut mail = envelope(1, "Abrechnung");
    mail.flags.flagged = true;
    let key = save(&mut store, folder, &mail).unwrap();
    write_long(&mut store, key);
    store
        .judge_waiting(&TimeZone::UTC, Duration::from_secs(10))
        .unwrap();

    store
        .db
        .execute("UPDATE messages SET spam_score = 1.0", [])
        .unwrap();

    assert_eq!(first_task(&mut store), None);
}
