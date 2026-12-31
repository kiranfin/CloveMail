//! Why a mail is on the start page, what is said about its sender and the answers that are
//! waited for.

use clove_core::{
    importance::Choice,
    mail::{AccountId, Envelope, Flags, FolderRole, Mailbox, MessageKey},
};
use clove_store::NewMessage;
use gpui_kit::{Modifiers, MouseButton, TestAppContext};
use jiff::Timestamp;

use crate::common::{App, World};
use crate::start::{Arrives, fetched, important, line, started};

const SENDER: &str = "max@example.org";

fn said(world: &World) -> Option<Choice> {
    world.mail_store().sender_choice(SENDER).unwrap()
}

fn plain(uid: u32) -> Arrives {
    Arrives {
        uid,
        subject: "Hallo",
        ago: 60,
        starred: false,
    }
}

#[gpui_kit::test]
fn why_here_opens_a_card_that_escape_closes(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[important(1, 60)]);
    assert!(!app.shows("why-card"));

    app.click("task-why");
    assert!(app.shows("why-card") && app.shows("why-always") && app.shows("why-never"));

    app.press("escape");
    assert!(!app.shows("why-card"));
    // The list has the keyboard again.
    app.press("space");
    assert!(!app.shows(line(1)));
}

#[gpui_kit::test]
fn never_important_takes_the_mail_off_and_can_be_taken_back(cx: &mut TestAppContext) {
    let world = World::new();
    // A star beats what is said about the sender, so this one is important as it is.
    world
        .mail_store()
        .set_sender(SENDER, Some(Choice::Always))
        .unwrap();
    let mut app = started(&world, cx, &[plain(1)]);
    assert!(app.shows(line(1)));

    app.click("task-why");
    app.click("why-never");

    assert!(!app.shows(line(1)) && app.shows("judged"));
    assert_eq!(said(&world), Some(Choice::Never));
    app.click("undo-done");
    assert!(app.shows(line(1)) && !app.shows("judged"));
    assert_eq!(said(&world), Some(Choice::Always));
}

#[gpui_kit::test]
fn always_important_is_said_and_taken_back_by_a_second_click(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[important(1, 60)]);

    app.click("task-why");
    app.click("why-always");
    assert_eq!(said(&world), Some(Choice::Always));
    assert!(app.shows(line(1)) && app.shows("judged"));

    app.click("task-why");
    app.click("why-always");
    assert_eq!(said(&world), None);
}

/// Puts a mail to the property management into the sent folder.
fn sent(world: &World) -> MessageKey {
    let mut store = world.mail_store();
    let folder = store.folder(AccountId(1), FolderRole::Sent, "Sent");
    let mail = NewMessage {
        uid: 1,
        envelope: Envelope {
            message_id: Some("heating@x".to_owned()),
            to: vec![Mailbox::new("Hausverwaltung", "hv@example.org")],
            subject: "Frage zur Heizung".to_owned(),
            received: Timestamp::now().as_second() - 60,
            ..Envelope::default()
        },
        flags: Flags::default(),
        preview: String::new(),
    };
    let keys = store.save_messages(folder.unwrap().id, &[mail]).unwrap();
    keys[0].unwrap()
}

fn menu_on(app: &mut App<'_>, key: MessageKey) {
    let row = ("mail", u64::try_from(key.0).unwrap());
    let middle = app.cx.update(|window, _| {
        gpui_kit::test::TestWindowExt::find(window, row)
            .bounds()
            .center()
    });
    app.cx
        .simulate_mouse_down(middle, MouseButton::Right, Modifiers::none());
    app.settle();
}

#[gpui_kit::test]
fn a_waiting_mail_is_listed_opens_and_stops_waiting_by_its_menu(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[]);
    let key = sent(&world);
    world.mail_store().set_awaited(key, true).unwrap();
    fetched(&mut app, &world);
    app.click("nav-inbox");
    app.click("nav-start");
    let row = ("awaited", u64::try_from(key.0).unwrap());
    let label = app.label(row);
    assert!(label.contains("Frage zur Heizung") && label.contains("Hausverwaltung, seit"));

    app.click(row);
    assert!(app.shows("inbox-page"));
    menu_on(&mut app, key);
    // The last entry.
    app.press("up");
    app.press("enter");

    assert_eq!(world.mail_store().awaits(key).unwrap(), Some(false));
    app.click("nav-start");
    assert!(!app.shows("you-wait"));
}

#[gpui_kit::test]
fn a_mail_can_be_marked_while_it_is_written(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[]);
    app.click("new-mail");
    app.type_into("compose-to", "max@example.org,");
    app.type_into("compose-subject", "Holiday");

    app.click("await-reply");
    app.click("tool-send");

    let drafts = world.mail_store().draft(clove_core::compose::DraftId(1));
    assert!(drafts.unwrap().unwrap().awaits_reply);
}
