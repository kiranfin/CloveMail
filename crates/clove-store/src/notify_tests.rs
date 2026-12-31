use std::time::Duration;

use clove_core::mail::{Action, FolderId};
use jiff::tz::TimeZone;

use super::*;
use crate::{
    NewMessage, Snooze,
    testing::{Scratch, envelope, inbox, plan, save},
};

/// The second the tests take for now.
const NOW: i64 = 1_800_000_000;

/// A starred mail that came a minute before `NOW`, so that it is important.
fn mail(uid: u32) -> NewMessage {
    let mut mail = envelope(uid, "Hello");
    mail.envelope.received = NOW - 60;
    mail.envelope.message_id = Some(format!("{uid}@example.org"));
    mail.flags.flagged = true;
    mail
}

/// A store whose inbox was read once, with one mail that was there then.
fn read_once(scratch: &Scratch) -> (MailStore, FolderId, MessageKey) {
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let old = save(&mut store, folder, &mail(1)).unwrap();
    store.awaiting_rules(folder).unwrap();
    (store, folder, old)
}

/// A new mail that the rules and the importance are through with.
fn arrive(store: &mut MailStore, folder: FolderId, new: &NewMessage) -> MessageKey {
    let key = save(store, folder, new).unwrap();
    store.run_rules(key, &[], NOW).unwrap();
    judge(store);
    key
}

fn judge(store: &mut MailStore) {
    store
        .judge_waiting(&TimeZone::UTC, Duration::from_secs(10))
        .unwrap();
}

fn taken(store: &mut MailStore, now: i64) -> Vec<MessageKey> {
    let fresh = store.take_fresh(now).unwrap();
    fresh.into_iter().map(|one| one.key).collect()
}

#[test]
fn a_new_mail_is_handed_out_once_and_those_of_the_first_fetch_never() {
    let scratch = Scratch::new();
    let (mut store, folder, _) = read_once(&scratch);
    judge(&mut store);
    assert_eq!(taken(&mut store, NOW), []);

    let key = arrive(&mut store, folder, &mail(2));

    let fresh = store.take_fresh(NOW).unwrap();
    assert_eq!(fresh.len(), 1);
    assert_eq!(
        (fresh[0].key, fresh[0].at, fresh[0].important),
        (key, NOW - 60, true)
    );
    assert_eq!(fresh[0].address, "jo@example.org");
    assert_eq!(taken(&mut store, NOW), []);
}

#[test]
fn a_mail_waits_until_the_rules_are_through_and_a_read_one_is_no_news() {
    let scratch = Scratch::new();
    let (mut store, folder, _) = read_once(&scratch);
    let waits = save(&mut store, folder, &mail(2)).unwrap();
    judge(&mut store);
    assert_eq!(taken(&mut store, NOW), []);
    store.run_rules(waits, &[], NOW).unwrap();
    judge(&mut store);
    assert_eq!(taken(&mut store, NOW), [waits]);

    let mut read = mail(3);
    read.flags.seen = true;
    arrive(&mut store, folder, &read);
    assert_eq!(taken(&mut store, NOW), []);
}

#[test]
fn a_mail_stops_being_news_once_it_is_read_or_gone() {
    let scratch = Scratch::new();
    let (mut store, folder, _) = read_once(&scratch);
    let read = arrive(&mut store, folder, &mail(2));
    let archived = arrive(&mut store, folder, &mail(3));
    let open = arrive(&mut store, folder, &mail(4));
    let keys = [read, archived, open];
    assert_eq!(store.still_news(&keys, NOW).unwrap(), keys);

    store.apply(read, Action::SetSeen(true)).unwrap();
    store.remove_messages(folder, &[3]).unwrap();

    assert_eq!(store.still_news(&keys, NOW).unwrap(), [open]);
}

#[test]
fn a_mail_put_aside_is_told_of_when_its_time_comes() {
    let scratch = Scratch::new();
    let (mut store, _, key) = read_once(&scratch);
    judge(&mut store);
    let until = NOW + 3600;

    store
        .set_snooze(key, Some(Snooze { until, at: NOW }))
        .unwrap();

    assert_eq!(taken(&mut store, NOW), []);
    let fresh = store.take_fresh(until).unwrap();
    assert_eq!(
        (fresh[0].key, fresh[0].at, fresh[0].important),
        (key, until, true)
    );
}

#[test]
fn a_mail_brought_back_by_hand_is_not_told_of() {
    let scratch = Scratch::new();
    let (mut store, _, key) = read_once(&scratch);
    judge(&mut store);
    let later = Snooze {
        until: NOW + 3600,
        at: NOW,
    };
    store.set_snooze(key, Some(later)).unwrap();

    let now = NOW + 60;
    store
        .set_snooze(
            key,
            Some(Snooze {
                until: now,
                at: now,
            }),
        )
        .unwrap();

    assert_eq!(taken(&mut store, now), []);
}

#[test]
fn a_look_for_news_goes_only_through_what_waits() {
    let scratch = Scratch::new();
    let store = scratch.store();

    let steps = plan(&store, &format!("SELECT 1 FROM messages WHERE {READY}"));

    assert!(steps.contains("messages_notify"), "{steps}");
}
