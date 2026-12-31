//! Replying and forwarding: which address writes, who gets it and what is quoted.

use clove_core::{
    compose::Draft,
    mail::{AccountId, Body, Envelope, Flags, FolderRole, Mailbox, MessageKey, ReplyHeaders},
};
use clove_store::{MailStore, NewMessage};
use clove_sync::{ConnectError, SyncState};
use gpui_kit::TestAppContext;

use crate::common::{App, World};

const OTHERS: &[&str] = &["jo@web.de", "kim@example.org"];

fn add(app: &mut App<'_>, address: &str) {
    app.click("add-address");
    app.type_into("account-address", address);
    app.type_into("account-password", "secret");
    app.click("account-save");
}

fn body(headers: Option<ReplyHeaders>) -> Body {
    Body {
        text: Some("Bis Montag?".to_owned()),
        headers,
        ..Body::default()
    }
}

/// A mail in the inbox of the first address, written to `OTHERS`.
fn arrives(world: &World, headers: Option<ReplyHeaders>) -> MessageKey {
    let mut store = world.mail_store();
    let folder = store.folder(AccountId(1), FolderRole::Inbox, "INBOX");
    let new = NewMessage {
        uid: 1,
        envelope: Envelope {
            message_id: Some("b@x".to_owned()),
            from: Mailbox::new("Max", "max@example.org"),
            to: OTHERS.iter().map(|a| Mailbox::new("", a)).collect(),
            subject: "Termin".to_owned(),
            received: 1,
            ..Envelope::default()
        },
        flags: Flags::default(),
        preview: String::new(),
    };
    let keys = store.save_messages(folder.unwrap().id, &[new]).unwrap();
    let key = keys[0].unwrap();
    store.save_body(key, &body(headers), &[], "").unwrap();
    key
}

/// Two addresses, and the mail picked in the inbox.
fn reading<'a>(
    world: &World,
    cx: &'a mut TestAppContext,
    headers: Option<ReplyHeaders>,
) -> App<'a> {
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");
    add(&mut app, "jo@web.de");
    let key = arrives(world, headers);
    world.servers.tell(1, SyncState::UpToDate { mails: 1 });
    app.settle();
    app.click("nav-inbox");
    app.click(("mail", u64::try_from(key.0).unwrap()));
    app
}

/// What was saved after a word was typed into the open draft.
fn written(app: &mut App<'_>, world: &World) -> Draft {
    app.type_into("compose-subject", "!");
    app.press("ctrl-w");
    world.mail_store().drafts().unwrap().remove(0).draft
}

fn addresses(boxes: &[Mailbox]) -> Vec<&str> {
    boxes.iter().map(Mailbox::address).collect()
}

#[gpui_kit::test]
fn a_reply_comes_from_the_address_written_to_and_goes_to_the_sender(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = reading(&world, cx, Some(ReplyHeaders::default()));

    app.click("tool-reply");

    assert!(app.shows("composer") && app.shows("remove-quote"));
    let draft = written(&mut app, &world);
    assert_eq!(draft.from, "jo@web.de");
    assert_eq!(addresses(&draft.to), ["max@example.org"]);
    assert_eq!(draft.subject, "Re: Termin!");
    assert!(
        draft
            .text
            .ends_with("Max <max@example.org>:\n> Bis Montag?\n")
    );
    assert!(draft.text.starts_with("\n\nAm "), "{}", draft.text);
    assert_eq!(draft.thread.in_reply_to.as_deref(), Some("b@x"));
}

#[gpui_kit::test]
fn reply_to_all_and_reply_to_follow_the_headers(cx: &mut TestAppContext) {
    let world = World::new();
    let headers = ReplyHeaders {
        reply_to: vec![Mailbox::new("", "desk@example.org")],
        ..ReplyHeaders::default()
    };
    let mut app = reading(&world, cx, Some(headers));

    app.press("ctrl-shift-r");

    let draft = written(&mut app, &world);
    assert_eq!(
        addresses(&draft.to),
        ["desk@example.org", "kim@example.org"]
    );
}

#[gpui_kit::test]
fn a_forwarded_mail_has_no_recipient_and_says_where_it_came_from(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = reading(&world, cx, Some(ReplyHeaders::default()));

    app.press("ctrl-shift-f");

    assert!(!app.shows("remove-quote"));
    let draft = written(&mut app, &world);
    assert_eq!(draft.to.len(), 0);
    assert_eq!(draft.subject, "Fwd: Termin!");
    assert!(draft.text.contains("Von: Max <max@example.org>\n"));
    assert!(draft.text.contains("Betreff: Termin\n"));
}

#[gpui_kit::test]
fn one_click_takes_the_quote_out(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = reading(&world, cx, Some(ReplyHeaders::default()));
    app.press("ctrl-r");

    app.click("remove-quote");

    assert!(!app.shows("remove-quote"));
    assert_eq!(written(&mut app, &world).text, "");
}

#[gpui_kit::test]
fn an_answer_that_was_not_touched_leaves_nothing_behind(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = reading(&world, cx, Some(ReplyHeaders::default()));

    app.press("ctrl-r");
    app.press("ctrl-w");
    app.press("ctrl-r");
    app.click("tool-discard");

    assert!(!app.shows("composer") && !app.shows("discard-yes"));
    assert_eq!(world.mail_store().drafts().unwrap().len(), 0);
}

#[gpui_kit::test]
fn a_mail_saved_without_its_headers_is_fetched_again_first(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = reading(&world, cx, None);
    let file = world.originals().with_file_name("mail.db");
    *world.servers.delivers.lock().unwrap() = Some(Box::new(move |key| {
        let headers = ReplyHeaders {
            reply_to: vec![Mailbox::new("", "desk@example.org")],
            ..ReplyHeaders::default()
        };
        let mut store = MailStore::open(&file).unwrap();
        store.save_body(key, &body(Some(headers)), &[], "").unwrap();
    }));

    app.press("ctrl-r");

    assert_eq!(world.servers.loads.lock().unwrap().len(), 1);
    let draft = written(&mut app, &world);
    assert_eq!(addresses(&draft.to), ["desk@example.org"]);
}

#[gpui_kit::test]
fn without_a_connection_such_a_mail_is_not_answered(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = reading(&world, cx, None);
    *world.servers.load_fails.lock().unwrap() = Some(ConnectError::Lost.into());

    app.press("ctrl-r");

    assert!(!app.shows("composer") && app.shows("draft-note"));
}

#[gpui_kit::test]
fn there_is_nothing_to_answer_without_a_picked_mail(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");
    app.click("nav-inbox");

    app.press("ctrl-r");
    app.click("tool-reply");

    assert!(!app.shows("composer"));
}
