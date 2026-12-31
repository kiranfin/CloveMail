use clove_core::{
    compose::{Draft, DraftId, Event, Failure, State},
    mail::{SendSettings, Server, Tls},
};

use crate::{
    MailStore,
    testing::{Scratch, count, inbox},
};

fn queued(store: &mut MailStore, due: i64) -> DraftId {
    let (account, _) = inbox(store);
    let draft = Draft::new(account, "jo@example.org".to_owned());
    let id = store.save_draft(None, &draft, 1).unwrap().unwrap();
    assert!(store.queue(id, "<a@x>", b"bytes", due).unwrap());
    id
}

fn state_of(store: &MailStore, id: DraftId) -> State {
    store.outbox_mail(id).unwrap().unwrap().state
}

#[test]
fn a_queued_mail_waits_and_is_taken_only_once() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let id = queued(&mut store, 100);

    assert_eq!(store.waiting_mails().unwrap()[0].due, 100);
    assert!(!store.queue(id, "<b@x>", b"other", 1).unwrap());
    assert_eq!(store.move_mail(id, Event::Start, 99).unwrap(), None);
    let taken = store.move_mail(id, Event::Start, 100).unwrap();
    assert_eq!(taken, Some(State::Sending { attempts: 1 }));
    assert_eq!(store.move_mail(id, Event::Start, 100).unwrap(), None);
    assert_eq!(store.waiting_mails().unwrap(), []);
}

#[test]
fn a_draft_on_its_way_cannot_be_changed_until_it_is_taken_back() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let id = queued(&mut store, 100);
    let draft = store.draft(id).unwrap().unwrap();

    assert_eq!(store.save_draft(Some(id), &draft, 2).unwrap(), None);
    store.move_mail(id, Event::Edit, 0).unwrap();
    assert_eq!(store.save_draft(Some(id), &draft, 2).unwrap(), Some(id));
    assert!(store.queue(id, "<b@x>", b"new", 200).unwrap());
    assert_eq!(store.outbox_mail(id).unwrap().unwrap().bytes, b"new");
}

#[test]
fn a_failure_and_the_refused_recipients_are_kept() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let id = queued(&mut store, 0);
    store.move_mail(id, Event::Start, 0).unwrap();
    let refused = ["a@example.org".to_owned()];
    store.note_refused(id, &refused).unwrap();
    store
        .move_mail(id, Event::Refused(Failure::Recipients), 0)
        .unwrap();
    drop(store);

    let mail = scratch.store().outbox_mail(id).unwrap().unwrap();

    assert_eq!(mail.state, State::Failed(Failure::Recipients));
    assert_eq!(mail.refused, refused);
}

#[test]
fn after_a_restart_a_waiting_mail_is_a_draft_and_a_sending_one_unknown() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let waiting = queued(&mut store, 100);
    let sending = queued(&mut store, 0);
    store.move_mail(sending, Event::Start, 0).unwrap();

    assert_eq!(store.recover_outbox().unwrap(), 1);
    assert_eq!(store.recover_outbox().unwrap(), 0);

    assert_eq!(state_of(&store, waiting), State::Draft);
    assert_eq!(state_of(&store, sending), State::Unknown);
}

#[test]
fn removing_the_account_empties_its_outbox_and_the_server_for_sending_is_kept() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let id = queued(&mut store, 0);
    let account = store.draft(id).unwrap().unwrap().account;
    assert_eq!(store.sending_server(account).unwrap(), None);
    let server = Server {
        host: "smtp.example.org".to_owned(),
        port: 587,
        tls: Tls::StartTls,
    };
    let send = SendSettings {
        server: Some(server.clone()),
        ..SendSettings::default()
    };
    store.set_send_settings(account, &send).unwrap();
    assert_eq!(store.sending_server(account).unwrap(), Some(server));

    store.remove_account(account).unwrap();

    assert_eq!(count(&store, "outbox"), 0);
}

#[test]
fn a_marked_mail_waits_for_an_answer_once_it_is_out() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, _) = inbox(&mut store);
    let mut draft = Draft::new(account, "jo@example.org".to_owned());
    draft.awaits_reply = true;
    let id = store.save_draft(None, &draft, 1).unwrap().unwrap();
    store.queue(id, "<a@x>", b"bytes", 0).unwrap();
    store.move_mail(id, Event::Start, 0).unwrap();
    assert_eq!(count(&store, "awaited"), 0);

    store.move_mail(id, Event::Accepted, 0).unwrap();

    let marked: String = store
        .db
        .query_row("SELECT message_id FROM awaited", [], |row| row.get(0))
        .unwrap();
    assert_eq!(marked, "a@x");
}
