use std::time::Duration;

use clove_core::mail::{Envelope, Flags, Mailbox};
use jiff::tz::TimeZone;

use super::*;
use crate::{
    NewMessage,
    testing::{Scratch, envelope, inbox, plan, save},
};

/// The second the tests take for now.
const NOW: i64 = 1_800_000_000;

/// A mail to the user that came `ago` seconds before `NOW`.
fn mail(uid: u32, subject: &str, ago: i64) -> NewMessage {
    let mut mail = envelope(uid, subject);
    mail.envelope.received = NOW - ago;
    mail.envelope.message_id = Some(format!("<{uid}@example.org>"));
    mail
}

/// Starred, which makes a mail important whatever else it shows.
fn starred(uid: u32, ago: i64) -> NewMessage {
    NewMessage {
        flags: Flags {
            flagged: true,
            ..Flags::default()
        },
        ..mail(uid, "Hello", ago)
    }
}

fn judged(store: &mut MailStore) -> Today {
    store
        .judge_waiting(&TimeZone::UTC, Duration::from_secs(10))
        .unwrap();
    store.today(NOW, &TimeZone::UTC).unwrap()
}

#[test]
fn an_important_mail_stays_for_two_weeks_until_something_is_done() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, folder) = inbox(&mut store);
    let open = save(&mut store, folder, &starred(1, 60)).unwrap();
    save(&mut store, folder, &starred(2, OPEN_FOR + 60));
    let mut answered = starred(3, 60);
    answered.flags.answered = true;
    save(&mut store, folder, &answered);
    let replied = starred(4, 60);
    save(&mut store, folder, &replied);
    let sent = store.folder(account, FolderRole::Sent, "Sent").unwrap().id;
    let mut reply = mail(5, "Re", 30);
    reply.envelope.in_reply_to = replied.envelope.message_id;
    save(&mut store, sent, &reply);

    let keys = |today: Today| today.tasks.iter().map(|t| t.key).collect::<Vec<_>>();
    assert_eq!(keys(judged(&mut store)), [open]);

    store.set_done(open, true).unwrap();
    assert_eq!(keys(judged(&mut store)), []);
    store.set_done(open, false).unwrap();
    assert_eq!(keys(judged(&mut store)), [open]);
}

#[test]
fn a_task_says_why_and_names_its_day_and_first_words() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let mut asked = mail(1, "Bitte bis 31.12.2027 anmelden", 60);
    asked.preview = "Bitte melde dich an.".to_owned();
    asked.flags.flagged = true;
    save(&mut store, folder, &asked);

    let task = judged(&mut store).tasks.remove(0);

    assert_eq!(task.reason, Some(Reason::Starred));
    assert_eq!(
        task.deadline,
        Some(jiff::civil::date(2027, 12, 31)),
        "also for a mail that a star alone made important"
    );
    assert_eq!(task.opening, "Bitte melde dich an.");
    assert_eq!(task.from, Mailbox::new("Max", "max@example.org"));
}

#[test]
fn a_new_code_has_its_line_and_is_counted_later() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let code = |uid, ago| NewMessage {
        envelope: Envelope {
            from: Mailbox::new("Portal", "no-reply@example.org"),
            ..mail(uid, "Dein Anmeldecode: 482913", ago).envelope
        },
        ..mail(uid, "", ago)
    };
    let new = save(&mut store, folder, &code(1, 60)).unwrap();
    let old = save(&mut store, folder, &code(2, CODE_FOR + 60)).unwrap();

    let today = judged(&mut store);

    assert_eq!(today.codes.len(), 1);
    assert_eq!(
        (today.codes[0].key, today.codes[0].code.as_str()),
        (new, "482913")
    );
    let counted: Vec<_> = today.waiting.iter().flat_map(|w| w.mails.clone()).collect();
    assert_eq!(counted, [old]);
}

#[test]
fn only_new_and_judged_mails_can_wait_each_in_one_kind() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let person = save(&mut store, folder, &mail(1, "Hello", 60)).unwrap();
    let order = save(&mut store, folder, &mail(2, "Deine Bestellung", 30)).unwrap();
    let mut read = mail(3, "Seen", 60);
    read.flags.seen = true;
    save(&mut store, folder, &read);
    assert_eq!(
        store.today(NOW, &TimeZone::UTC).unwrap().waiting,
        [],
        "not judged yet"
    );

    let waiting = judged(&mut store).waiting;

    let found: Vec<_> = waiting.into_iter().map(|w| (w.kind, w.mails)).collect();
    assert_eq!(
        found,
        [(Kind::Personal, vec![person]), (Kind::Orders, vec![order])]
    );
}

#[test]
fn the_time_of_the_last_fetch_is_kept() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, _) = inbox(&mut store);
    assert!(store.today(NOW, &TimeZone::UTC).unwrap().synced.is_empty());

    store.set_synced(account, NOW - 5).unwrap();

    assert_eq!(
        store.today(NOW, &TimeZone::UTC).unwrap().synced[&account],
        NOW - 5
    );
}

#[test]
fn the_start_page_does_not_go_through_all_mails() {
    let scratch = Scratch::new();
    let store = scratch.store();

    let steps = plan(&store, OPEN);

    assert!(steps.contains("messages_arrived"), "{steps}");
    assert!(steps.contains("messages_snoozed"), "{steps}");
    assert!(!steps.contains("SCAN messages"), "{steps}");
}
