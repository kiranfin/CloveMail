use std::time::Duration;

use clove_core::mail::{Body, FolderId, ReplyHeaders};
use jiff::tz::TimeZone;

use super::*;
use crate::{
    NewMessage, Today,
    testing::{Scratch, envelope, inbox, save},
};

/// The second the tests take for now.
const NOW: i64 = 1_800_000_000;
const DAY: i64 = 24 * 60 * 60;

/// A starred mail that came `ago` seconds before `NOW`, so that it is important.
fn mail(uid: u32, ago: i64) -> NewMessage {
    let mut mail = envelope(uid, "Hello");
    mail.envelope.received = NOW - ago;
    mail.envelope.message_id = Some(format!("{uid}@example.org"));
    mail.flags.flagged = true;
    mail
}

fn put_aside(store: &mut MailStore, key: MessageKey, until: i64) {
    let snooze = Snooze { until, at: NOW };
    store.set_snooze(key, Some(snooze)).unwrap();
}

fn today(store: &mut MailStore, now: i64) -> Today {
    store
        .judge_waiting(&TimeZone::UTC, Duration::from_secs(10))
        .unwrap();
    store.today(now, &TimeZone::UTC).unwrap()
}

fn waiting(store: &MailStore, now: i64) -> usize {
    store.snoozed(now).unwrap().len()
}

fn one(scratch: &Scratch) -> (MailStore, FolderId, MessageKey) {
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let key = save(&mut store, folder, &mail(1, 60)).unwrap();
    (store, folder, key)
}

#[test]
fn a_mail_put_aside_leaves_until_its_time_and_comes_back_as_one() {
    let scratch = Scratch::new();
    let (mut store, _, key) = one(&scratch);

    put_aside(&mut store, key, NOW + DAY);

    assert_eq!(today(&mut store, NOW).tasks, []);
    assert_eq!(store.inbox(NOW).unwrap(), []);
    assert_eq!(store.unread(NOW).unwrap(), []);
    assert_eq!(waiting(&store, NOW), 1);
    let back = today(&mut store, NOW + DAY);
    assert!(back.tasks[0].returned);
    assert_eq!(store.inbox(NOW + DAY).unwrap().len(), 1);
    assert_eq!(store.unread(NOW + DAY).unwrap()[0].1, 1);
    assert_eq!(waiting(&store, NOW + DAY), 0);
}

#[test]
fn it_is_still_waiting_after_a_restart_and_returns_after_its_time() {
    let scratch = Scratch::new();
    let (mut store, _, key) = one(&scratch);
    put_aside(&mut store, key, NOW + 30 * DAY);
    drop(store);

    let mut store = scratch.store();

    assert_eq!(waiting(&store, NOW), 1);
    // Long past the two weeks it would stay for otherwise.
    assert_eq!(today(&mut store, NOW + 40 * DAY).tasks.len(), 1);
    assert_eq!(today(&mut store, NOW + 45 * DAY).tasks, []);
}

#[test]
fn what_it_was_before_is_told_so_that_it_can_be_taken_back() {
    let scratch = Scratch::new();
    let (mut store, _, key) = one(&scratch);

    let first = Snooze {
        until: NOW + DAY,
        at: NOW,
    };
    assert_eq!(store.set_snooze(key, Some(first)).unwrap(), None);
    assert_eq!(store.set_snooze(key, None).unwrap(), Some(first));

    assert!(!today(&mut store, NOW).tasks[0].returned);
}

#[test]
fn a_new_answer_brings_it_back_at_once() {
    let scratch = Scratch::new();
    let (mut store, folder, key) = one(&scratch);
    put_aside(&mut store, key, NOW + DAY);
    let mut old = mail(2, 30);
    old.envelope.in_reply_to = Some("1@example.org".to_owned());

    save(&mut store, folder, &old);
    assert_eq!(waiting(&store, NOW), 1, "it was there before");

    let mut new = mail(3, -60);
    new.envelope.in_reply_to = Some("1@example.org".to_owned());
    save(&mut store, folder, &new);
    assert_eq!(waiting(&store, NOW + 60), 0);
}

#[test]
fn an_answer_further_down_is_known_by_its_content() {
    let scratch = Scratch::new();
    let (mut store, folder, key) = one(&scratch);
    put_aside(&mut store, key, NOW + DAY);
    let mut later = mail(2, -60);
    later.envelope.in_reply_to = Some("other@example.org".to_owned());
    let later = save(&mut store, folder, &later).unwrap();
    assert_eq!(waiting(&store, NOW + 60), 1);
    let body = Body {
        headers: Some(ReplyHeaders {
            references: vec!["1@example.org".to_owned(), "other@example.org".to_owned()],
            ..ReplyHeaders::default()
        }),
        ..Body::default()
    };

    store.save_body(later, &body, &[], "").unwrap();

    assert_eq!(waiting(&store, NOW + 60), 0);
}
