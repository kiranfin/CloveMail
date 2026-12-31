use std::time::Duration;

use clove_core::importance::{Choice, Reason};
use clove_core::mail::Action;
use jiff::tz::TimeZone;

use super::*;
use crate::testing::{Scratch, envelope, inbox, save};

/// The second the tests take for now.
const NOW: i64 = 1_800_000_000;

fn reasons(store: &mut MailStore) -> Vec<Reason> {
    store
        .judge_waiting(&TimeZone::UTC, Duration::from_secs(10))
        .unwrap();
    let today = store.today(NOW, &TimeZone::UTC).unwrap();
    today.tasks.into_iter().flat_map(|t| t.reasons).collect()
}

#[test]
fn what_is_said_about_a_sender_judges_their_mails_again() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let mut mail = envelope(1, "Hello");
    mail.envelope.received = NOW - 60;
    save(&mut store, folder, &mail);
    assert_eq!(reasons(&mut store), []);

    let before = store.set_sender("MAX@example.org", Some(Choice::Always));

    assert_eq!(before.unwrap(), None);
    assert_eq!(reasons(&mut store), [Reason::AlwaysImportant]);
    let before = store.set_sender("max@example.org", Some(Choice::Never));
    assert_eq!(before.unwrap(), Some(Choice::Always));
    assert_eq!(reasons(&mut store), []);
    store.set_sender("max@example.org", None).unwrap();
    assert_eq!(store.sender_choice("max@example.org").unwrap(), None);
}

#[test]
fn a_rule_can_make_a_mail_important_but_not_against_the_sender() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let mut mail = envelope(1, "Hello");
    mail.envelope.received = NOW - 60;
    let key = save(&mut store, folder, &mail).unwrap();

    store.apply(key, Action::SetImportant(true)).unwrap();

    assert_eq!(reasons(&mut store), [Reason::AlwaysImportant]);
    assert_eq!(store.pending_actions(folder).unwrap().len(), 0);
    store
        .set_sender("max@example.org", Some(Choice::Never))
        .unwrap();
    assert_eq!(reasons(&mut store), []);
}

#[test]
fn what_was_said_is_listed_by_the_alphabet_until_taken_back() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let said = [
        ("zoe@example.org", Choice::Never),
        ("Ada@example.org", Choice::Always),
    ];
    for (address, choice) in said {
        store.set_sender(address, Some(choice)).unwrap();
    }

    let listed = store.said_senders().unwrap();

    let expected = [
        ("Ada@example.org".to_owned(), Choice::Always),
        ("zoe@example.org".to_owned(), Choice::Never),
    ];
    assert_eq!(listed, expected);
    store.set_sender("ada@example.org", None).unwrap();
    assert_eq!(store.said_senders().unwrap().len(), 1);
}
