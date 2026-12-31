//! Mails through the outbox to a server inside the test, which fails where it is told to.

use std::{
    path::Path,
    sync::{Arc, Mutex},
    time::SystemTime,
};

use clove_core::{
    compose::{Draft, State},
    mail::{Mailbox, SendSettings, Server, Tls},
};

use tokio::time;

mod graph;

use super::*;
use crate::{
    Connector, Syncer,
    fake_server::{
        Mood, PASSWORD,
        smtp::{self, Fault, Mailroom},
    },
    send::{Outgoing, build_mail, new_message_id},
    slots::Slots,
    testing::{Scratch, account, connector},
    worker::{Pace, events},
};

const PATIENCE: Duration = Duration::from_secs(5);
const SHORT: Duration = Duration::from_millis(400);

struct Desk {
    scratch: Scratch,
    account: Account,
}

impl Desk {
    /// An account that sends through the server on `port`.
    fn new(port: u16, tls: Tls) -> Self {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let settings = account(1, Tls::Direct);
        let id = store.add_account(&settings).unwrap();
        let server = Server {
            host: "127.0.0.1".to_owned(),
            port,
            tls,
        };
        let send = SendSettings {
            server: Some(server),
            ..SendSettings::default()
        };
        store.set_send_settings(id, &send).unwrap();
        let account = Account { id, settings };
        Self { scratch, account }
    }

    fn draft(&self, text: &str) -> Draft {
        let mut draft = Draft::new(self.account.id, "jo@example.org".to_owned());
        draft.to = vec![Mailbox::new("Max", "max@example.org")];
        draft.bcc = vec![Mailbox::new("", "kim@example.org")];
        text.clone_into(&mut draft.text);
        draft
    }

    /// Saves the draft and puts it into the outbox, due at once. Returns its bytes too.
    fn queue(&self, draft: &Draft) -> (DraftId, Vec<u8>) {
        let mut store = self.scratch.store();
        let id = store.save_draft(None, draft, 0).unwrap().unwrap();
        let message_id = new_message_id(&draft.from).unwrap();
        let built = build_mail(&Outgoing {
            draft,
            sender_name: "Jo",
            files: &[],
            message_id: &message_id,
            date: SystemTime::now(),
        })
        .unwrap();
        assert!(store.queue(id, &message_id, &built.wire, 0).unwrap());
        (id, built.wire)
    }

    async fn send_with(&self, connector: Connector, password: &str) -> Option<Duration> {
        let around = surroundings(&self.scratch.database(), connector);
        let senders = Senders::default();
        senders.know(self.account.clone(), password.into());
        send_due(&around, &senders).await.unwrap()
    }

    async fn send(&self) -> Option<Duration> {
        self.send_with(connector(PATIENCE), PASSWORD).await
    }

    fn mail(&self, id: DraftId) -> clove_store::OutboxMail {
        self.scratch.store().outbox_mail(id).unwrap().unwrap()
    }

    fn state(&self, id: DraftId) -> State {
        self.mail(id).state
    }
}

fn surroundings(database: &Path, connector: Connector) -> Surroundings {
    Surroundings {
        database: database.to_owned(),
        connector: Some(Arc::new(connector)),
        pace: Pace {
            poll: PATIENCE,
            idle: PATIENCE,
            retry: PATIENCE,
            settle: PATIENCE,
            filed: SHORT,
            sweep: Duration::from_mins(15),
        },
        events: events().0,
        slots: Slots::default(),
        disturbed: Arc::default(),
    }
}

fn security(mood: Mood) -> Tls {
    if mood == Mood::Direct {
        Tls::Direct
    } else {
        Tls::StartTls
    }
}

/// One queued mail after one try against a server with `fault`.
async fn tried(
    mood: Mood,
    fault: Fault,
    text: &str,
    patience: Duration,
) -> (Desk, DraftId, Arc<Mutex<Mailroom>>) {
    let (port, room) = smtp::start(mood, fault).await;
    let desk = Desk::new(port, security(mood));
    let (id, _) = desk.queue(&desk.draft(text));
    desk.send_with(connector(patience), PASSWORD).await;
    (desk, id, room)
}

async fn outcome(fault: Fault, text: &str) -> State {
    let (desk, id, _) = tried(Mood::Direct, fault, text, PATIENCE).await;
    desk.state(id)
}

fn is_retry(state: State) -> bool {
    matches!(state, State::Waiting { due, attempts: 1 } if due >= now() + 50)
}

#[tokio::test]
async fn a_mail_arrives_as_it_was_built_and_only_over_an_encrypted_line() {
    for mood in [Mood::Direct, Mood::StartTls] {
        let (port, room) = smtp::start(mood, Fault::Nothing).await;
        let desk = Desk::new(port, security(mood));
        let (id, wire) = desk.queue(&desk.draft("Grüße\n.\n..dot"));

        assert_eq!(desk.send().await, None);

        assert_eq!(desk.state(id), State::Sent, "{mood:?}");
        let room = room.lock().unwrap();
        let mail = &room.mails[0];
        assert_eq!(mail.data, wire);
        assert!(mail.envelope[0].starts_with("MAIL FROM:<jo@example.org>"));
        assert_eq!(
            mail.envelope[1..],
            ["RCPT TO:<max@example.org>", "RCPT TO:<kim@example.org>"]
        );
        assert!(room.heard("EHLO [127.0.0.1]"));
        let mut early = room.heard.iter().filter(|(encrypted, _)| !encrypted);
        assert!(early.all(|(_, line)| line.starts_with("EHLO") || line == "STARTTLS"));
    }
}

#[tokio::test]
async fn a_wrong_password_is_said_at_once_and_nothing_is_handed_over() {
    let (port, room) = smtp::start(Mood::Direct, Fault::Nothing).await;
    let desk = Desk::new(port, Tls::Direct);
    let (id, _) = desk.queue(&desk.draft("Hi"));

    desk.send_with(connector(PATIENCE), "wrong").await;

    assert_eq!(desk.state(id), State::Failed(Failure::Login));
    assert!(!room.lock().unwrap().heard("MAIL"));
}

#[tokio::test]
async fn a_refused_recipient_is_named_and_the_others_get_the_mail() {
    let fault = Fault::NoSuchUser("max@");

    let (desk, id, room) = tried(Mood::Direct, fault, "Hi", PATIENCE).await;

    assert_eq!(desk.state(id), State::Sent);
    assert_eq!(desk.mail(id).refused, ["max@example.org"]);
    assert_eq!(room.lock().unwrap().mails.len(), 1);
}

#[tokio::test]
async fn a_mail_nobody_is_taken_for_stays() {
    let fault = Fault::NoSuchUser("@example.org");

    let (desk, id, room) = tried(Mood::Direct, fault, "Hi", PATIENCE).await;

    assert_eq!(desk.state(id), State::Failed(Failure::Recipients));
    assert_eq!(desk.mail(id).refused.len(), 2);
    assert!(!room.lock().unwrap().heard("DATA"));
}

#[tokio::test]
async fn a_mail_over_the_size_limit_is_not_even_started() {
    let fault = Fault::SizeLimit(100);

    let (desk, id, room) = tried(Mood::Direct, fault, "Hi", PATIENCE).await;

    assert_eq!(desk.state(id), State::Failed(Failure::TooLarge));
    assert!(!room.lock().unwrap().heard("MAIL"));
    let store = desk.scratch.store();
    let account = store.accounts().unwrap()[0].id;
    assert_eq!(store.size_limit(account).unwrap(), Some(100));
}

#[tokio::test]
async fn a_line_lost_before_the_text_is_tried_again() {
    assert!(is_retry(outcome(Fault::HangUpOnData, "Hi").await));
    assert!(is_retry(outcome(Fault::Busy, "Hi").await));
}

#[tokio::test]
async fn a_line_lost_within_the_text_is_tried_again() {
    // More than the line can take before the server is gone.
    let long = "A line of a long mail.\n".repeat(400_000);

    assert!(is_retry(outcome(Fault::HangUpInText, &long).await));
}

#[tokio::test]
async fn a_line_lost_after_the_text_leaves_it_unknown_and_nothing_is_sent_twice() {
    for fault in [Fault::HangUpAfterText, Fault::SilentAfterText] {
        let (desk, id, room) = tried(Mood::Direct, fault, "Hi", SHORT).await;

        assert_eq!(desk.state(id), State::Unknown, "{fault:?}");
        assert_eq!(desk.send().await, None);
        assert_eq!(room.lock().unwrap().mails.len(), 1, "{fault:?}");
    }
}

#[tokio::test]
async fn a_text_that_is_turned_down_is_said_at_once() {
    let state = outcome(Fault::RejectText, "Hi").await;

    assert_eq!(state, State::Failed(Failure::Refused));
}

#[tokio::test]
async fn a_server_that_cannot_be_reached_is_tried_again() {
    // A port nobody listens on.
    let desk = Desk::new(1, Tls::Direct);
    let (id, _) = desk.queue(&desk.draft("Hi"));

    desk.send().await;

    assert!(is_retry(desk.state(id)));
}

#[tokio::test]
async fn nothing_is_said_to_a_server_without_encryption_or_a_trusted_certificate() {
    let (desk, id, room) = tried(Mood::NoStartTls, Fault::Nothing, "Hi", PATIENCE).await;
    assert_eq!(desk.state(id), State::Failed(Failure::Insecure));
    assert!(!room.lock().unwrap().heard("AUTH"));

    let (port, room) = smtp::start(Mood::Direct, Fault::Nothing).await;
    let desk = Desk::new(port, Tls::Direct);
    let (id, _) = desk.queue(&desk.draft("Hi"));
    desk.send_with(Connector::new().unwrap(), PASSWORD).await;
    assert_eq!(desk.state(id), State::Failed(Failure::Insecure));
    assert_eq!(room.lock().unwrap().heard, []);
}

#[tokio::test]
async fn an_account_without_a_known_server_sends_nothing() {
    let desk = Desk::new(1, Tls::Direct);
    let mut store = desk.scratch.store();
    let none = SendSettings::default();
    store.set_send_settings(desk.account.id, &none).unwrap();
    let (id, _) = desk.queue(&desk.draft("Hi"));

    desk.send().await;

    assert_eq!(desk.state(id), State::Failed(Failure::Settings));
}

#[tokio::test]
async fn a_mail_waits_for_its_time_and_for_its_account() {
    let (port, room) = smtp::start(Mood::Direct, Fault::Nothing).await;
    let desk = Desk::new(port, Tls::Direct);
    let (id, wire) = desk.queue(&desk.draft("Hi"));
    let around = surroundings(&desk.scratch.database(), connector(PATIENCE));
    assert_eq!(send_due(&around, &Senders::default()).await.unwrap(), None);

    let mut store = desk.scratch.store();
    store.move_mail(id, Event::Edit, 0).unwrap();
    assert!(store.queue(id, "<a@x>", &wire, now() + 30).unwrap());
    let wait = desk.send().await.unwrap();

    assert!(wait > Duration::from_secs(25) && wait <= Duration::from_secs(30));
    assert_eq!(room.lock().unwrap().heard, []);
}

/// Waits until the outbox of the running thread shows what is expected.
async fn until(desk: &Desk, id: DraftId, expected: State) {
    for _ in 0..500 {
        if desk.state(id) == expected {
            return;
        }
        time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(desk.state(id), expected);
}

#[tokio::test]
async fn the_sync_thread_sends_new_mails_and_keeps_old_ones_back() {
    let (port, room) = smtp::start(Mood::Direct, Fault::Nothing).await;
    let desk = Desk::new(port, Tls::Direct);
    let (left_over, _) = desk.queue(&desk.draft("From the last run"));
    let around = surroundings(&desk.scratch.database(), connector(PATIENCE));
    let syncer = Syncer::with(around);
    syncer.watch(desk.account.clone(), PASSWORD);
    until(&desk, left_over, State::Draft).await;

    let (new, _) = desk.queue(&desk.draft("New"));
    syncer.send();
    until(&desk, new, State::Sent).await;

    assert_eq!(room.lock().unwrap().mails.len(), 1);
}
