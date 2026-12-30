use clove_core::mail::{Body, FolderRole, Mailbox, ReplyHeaders};

use super::*;
use crate::{
    NewMessage,
    testing::{Scratch, envelope, inbox, save},
};

fn sent_mail(uid: u32) -> NewMessage {
    let mut mail = envelope(uid, "Frage zur Heizung");
    mail.envelope.message_id = Some(format!("{uid}@example.org"));
    mail.envelope.to = vec![Mailbox::new("Hausverwaltung", "hv@example.org")];
    mail
}

/// A store with one sent mail that waits, its account and inbox.
fn waiting(scratch: &Scratch) -> (MailStore, FolderId, FolderId, MessageKey) {
    let mut store = scratch.store();
    let (account, folder) = inbox(&mut store);
    let sent = store.folder(account, FolderRole::Sent, "Sent").unwrap().id;
    let key = save(&mut store, sent, &sent_mail(1)).unwrap();
    store.set_awaited(key, true).unwrap();
    (store, folder, sent, key)
}

#[test]
fn a_marked_mail_waits_until_it_is_unmarked() {
    let scratch = Scratch::new();
    let (mut store, folder, _, key) = waiting(&scratch);

    let found = store.awaited().unwrap();

    assert_eq!(found.len(), 1);
    assert_eq!((found[0].key, found[0].sent), (key, 1));
    assert_eq!(found[0].to.as_ref().unwrap().shown_as(), "Hausverwaltung");
    assert_eq!(store.awaits(key).unwrap(), Some(true));
    store.set_awaited(key, false).unwrap();
    assert_eq!(store.awaited().unwrap(), []);
    // A received mail cannot wait.
    let other = save(&mut store, folder, &envelope(2, "Hi")).unwrap();
    store.set_awaited(other, true).unwrap();
    assert_eq!(store.awaits(other).unwrap(), None);
}

#[test]
fn an_answer_ends_the_waiting_but_an_own_follow_up_does_not() {
    let scratch = Scratch::new();
    let (mut store, folder, sent, _) = waiting(&scratch);
    let mut follow_up = sent_mail(2);
    follow_up.envelope.in_reply_to = Some("1@example.org".to_owned());
    save(&mut store, sent, &follow_up);
    assert_eq!(store.awaited().unwrap().len(), 1);

    let mut answer = envelope(3, "Re");
    answer.envelope.in_reply_to = Some("1@example.org".to_owned());
    save(&mut store, folder, &answer);

    assert_eq!(store.awaited().unwrap(), []);
}

#[test]
fn an_answer_further_down_the_conversation_ends_it_too() {
    let scratch = Scratch::new();
    let (mut store, folder, _, _) = waiting(&scratch);
    let key = save(&mut store, folder, &envelope(3, "Re")).unwrap();
    let body = Body {
        headers: Some(ReplyHeaders {
            references: vec!["1@example.org".to_owned(), "x@example.org".to_owned()],
            ..ReplyHeaders::default()
        }),
        ..Body::default()
    };

    store.save_body(key, &body, &[], "").unwrap();

    assert_eq!(store.awaited().unwrap(), []);
}
