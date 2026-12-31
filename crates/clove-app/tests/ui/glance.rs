//! "At a glance": when the sentences stand above a mail and on the start page, where a click
//! on one leads and how they are switched off.

use std::{sync::Arc, time::Duration};

use clove_core::{
    Glance,
    mail::{AccountId, Body, Checks, Envelope, Flags, FolderRole, Mailbox, MessageKey},
};
use clove_store::{ListedFolder, NewMessage};
use clove_sync::SyncState;
use gpui_kit::{
    ElementId, KeyDownEvent, KeyUpEvent, Keystroke, TestAppContext, px, size,
    test::TestWindowExt as _,
};
use jiff::{Timestamp, tz::TimeZone};

use crate::{
    common::{App, World},
    reader::{open_inbox, pick, started},
};

const DUE: &str = "Bitte überweisen Sie den Betrag von 184,90 EUR bis zum 6. März.";

/// Words that no sign matches, enough of them to make a mail long.
fn filler(paragraphs: usize) -> String {
    let one = "Seit vielen Jahren versorgen wir unsere Nachbarschaft zuverlässig und gern \
        und berichten an dieser Stelle über das, was uns in der Werkstatt bewegt, was wir \
        gebaut haben und was wir uns für die kommende Zeit vorgenommen haben.";
    vec![one; paragraphs].join("\n\n")
}

fn long() -> String {
    format!("{}\n\n{DUE}", filler(3))
}

/// A mail of the folder `name`, with a sender the provider found `checks` about.
fn mail(world: &World, name: &str, uid: u32, text: &str, checks: Checks) -> MessageKey {
    let mut store = world.mail_store();
    let folders = store.folders(AccountId(1)).unwrap();
    let folder = folders.iter().find(|folder| folder.name == name);
    let folder = match folder {
        Some(folder) => folder.id,
        None => {
            store
                .folder(AccountId(1), FolderRole::Inbox, name)
                .unwrap()
                .id
        }
    };
    let new = NewMessage {
        uid,
        envelope: Envelope {
            from: Mailbox::new("Stadtwerke", "post@example.org"),
            subject: "Abrechnung".to_owned(),
            checks,
            received: i64::from(uid),
            ..Envelope::default()
        },
        flags: Flags::default(),
        preview: String::new(),
    };
    let key = store.save_messages(folder, &[new]).unwrap()[0].unwrap();
    let body = Body {
        text: Some(text.to_owned()),
        ..Body::default()
    };
    store.save_body(key, &body, &[], "").unwrap();
    key
}

/// The app with one mail of the inbox on screen.
fn reading<'a>(world: &World, cx: &'a mut TestAppContext, text: &str, checks: Checks) -> App<'a> {
    let mut app = started(world, cx);
    let key = mail(world, "INBOX", 1, text, checks);
    open_inbox(&mut app, world);
    pick(&mut app, key);
    assert!(app.shows("reader-mail"));
    app
}

#[gpui_kit::test]
fn a_long_mail_shows_its_sentence_in_quotation_marks(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = reading(&world, cx, &long(), Checks::Fine);

    assert!(app.shows("glance-card"));
    assert_eq!(app.label(("glance", 0_u64)), format!("„{DUE}“"));
    assert!(!app.shows(("glance", 1_u64)));
}

#[gpui_kit::test]
fn nothing_stands_above_a_mail_without_a_sentence_that_matters(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = reading(&world, cx, &filler(3), Checks::Fine);

    assert!(!app.shows("glance-card"));
}

#[gpui_kit::test]
fn a_short_mail_gets_no_card(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = reading(&world, cx, DUE, Checks::Fine);

    assert!(!app.shows("glance-card"));
}

#[gpui_kit::test]
fn a_forged_sender_gets_no_card(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = reading(&world, cx, &long(), Checks::Forged);

    assert!(!app.shows("glance-card"));
}

#[gpui_kit::test]
fn a_mail_in_the_spam_folder_gets_no_card(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    let folder = |name: &str, role| ListedFolder {
        name: name.to_owned(),
        role: Some(role),
        delimiter: Some("/".to_owned()),
        selectable: true,
    };
    let there = [
        folder("INBOX", FolderRole::Inbox),
        folder("Spam", FolderRole::Spam),
    ];
    let mut store = world.mail_store();
    store.set_folders(AccountId(1), &there).unwrap();
    let key = mail(&world, "Spam", 1, &long(), Checks::Fine);
    let spam = store.folders(AccountId(1)).unwrap();
    let spam = spam.iter().find(|folder| folder.name == "Spam").unwrap().id;
    world.servers.tell(1, SyncState::FoldersChanged);
    app.settle();
    open_inbox(&mut app, &world);

    app.click(ElementId::NamedChild(
        Arc::new(("address", 1_u64).into()),
        "fold".into(),
    ));
    app.click(("folder", u64::try_from(spam.0).unwrap()));
    pick(&mut app, key);

    assert!(app.shows("spam-line") && !app.shows("glance-card"));
}

/// Presses tab until the keyboard is at the first sentence.
fn focus_sentence(app: &mut App<'_>) {
    for _ in 0..80 {
        app.press("tab");
        app.settle();
        let focused = app
            .cx
            .update(|window, _| window.find(("glance", 0_u64)).focused());
        if focused == Some(true) {
            return;
        }
    }
    panic!("the keyboard never reached the sentence");
}

/// The mail is long enough that its last sentence is below the window.
fn far_down(world: &World, cx: &mut TestAppContext) -> (f32, f32) {
    let text = format!("{}\n\n{DUE}\n\n{}", filler(12), filler(6));
    let mut app = reading(world, cx, &text, Checks::Fine);
    app.cx.simulate_resize(size(px(1100.), px(600.)));
    app.settle();
    let before = app.top("reader-mail");
    app.click(("glance", 0_u64));
    (before, app.top("reader-mail"))
}

#[gpui_kit::test]
fn a_click_on_a_sentence_scrolls_to_it(cx: &mut TestAppContext) {
    let world = World::new();

    let (before, after) = far_down(&world, cx);

    assert!(after < before - 100., "{before} {after}");
}

#[gpui_kit::test]
fn a_sentence_can_be_reached_and_pressed_with_the_keyboard(cx: &mut TestAppContext) {
    let world = World::new();
    let text = format!("{}\n\n{DUE}\n\n{}", filler(12), filler(6));
    let mut app = reading(&world, cx, &text, Checks::Fine);
    app.cx.simulate_resize(size(px(1100.), px(600.)));
    app.settle();
    let before = app.top("reader-mail");

    focus_sentence(&mut app);
    // A button is pressed when the key comes up again.
    let keystroke = Keystroke::parse("enter").unwrap();
    app.cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    app.cx.simulate_event(KeyUpEvent { keystroke });
    app.settle();

    assert!(app.top("reader-mail") < before - 100.);
}

#[gpui_kit::test]
fn another_mail_has_its_own_card_or_none(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    let with = mail(&world, "INBOX", 2, &long(), Checks::Fine);
    let without = mail(&world, "INBOX", 1, &filler(3), Checks::Fine);
    open_inbox(&mut app, &world);

    pick(&mut app, with);
    assert!(app.shows("glance-card"));
    pick(&mut app, without);
    assert!(!app.shows("glance-card"));
    pick(&mut app, with);
    assert!(app.shows("glance-card"));
}

/// The start page with one starred mail of this text, which makes it important.
fn start_with<'a>(world: &World, cx: &'a mut TestAppContext, text: &str) -> App<'a> {
    let mut app = started(world, cx);
    let mut store = world.mail_store();
    let folder = store.folder(AccountId(1), FolderRole::Inbox, "INBOX");
    let new = NewMessage {
        uid: 1,
        envelope: Envelope {
            from: Mailbox::new("Stadtwerke", "post@example.org"),
            subject: "Abrechnung".to_owned(),
            received: Timestamp::now().as_second() - 60,
            ..Envelope::default()
        },
        flags: Flags {
            flagged: true,
            ..Flags::default()
        },
        preview: String::new(),
    };
    let key = store.save_messages(folder.unwrap().id, &[new]).unwrap()[0].unwrap();
    let body = Body {
        text: Some(text.to_owned()),
        ..Body::default()
    };
    store.save_body(key, &body, &[], "").unwrap();
    store
        .judge_waiting(&TimeZone::system(), Duration::from_secs(10))
        .unwrap();
    world.servers.tell(1, SyncState::UpToDate { mails: 1 });
    app.settle();
    app
}

#[gpui_kit::test]
fn the_start_page_shows_the_sentence_in_place_of_the_first_words(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = start_with(&world, cx, &long());

    assert_eq!(app.label("task-opening"), format!("„{DUE}“"));
}

#[gpui_kit::test]
fn a_mail_without_a_sentence_keeps_its_first_words_on_the_start_page(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = start_with(&world, cx, &filler(3));

    assert!(app.label("task-opening").starts_with("Seit vielen Jahren"));
}

#[gpui_kit::test]
fn the_switch_takes_the_sentences_from_both_places_and_brings_them_back(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = start_with(&world, cx, &long());

    app.press("ctrl-,");
    app.click("section-reading");
    app.click("settings-glance");

    assert_eq!(world.saved_settings().glance, Glance::Hidden);
    app.press("escape");
    app.click("nav-start");
    assert!(app.label("task-opening").starts_with("Seit vielen Jahren"));
    app.click("task-read");
    assert!(app.shows("reader-mail") && !app.shows("glance-card"));

    app.press("ctrl-,");
    app.click("settings-glance");
    app.press("escape");
    app.click("nav-start");
    assert_eq!(app.label("task-opening"), format!("„{DUE}“"));
}
