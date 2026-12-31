//! The page of drafts: the list with its preview, written here and only on the server.

use clove_core::{
    compose::Draft,
    mail::{AccountId, Body, Envelope, Flags, FolderRole, Mailbox, MessageKey, ReplyHeaders},
};
use clove_store::{NewMessage, ServerDraft};
use clove_sync::{ConnectError, SyncState};
use gpui_kit::{
    InputEvent as _, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext,
    test::TestWindowExt as _,
};

use crate::common::{App, World};

fn add(app: &mut App<'_>) {
    app.click("add-address");
    app.type_into("account-address", "jo@gmx.de");
    app.type_into("account-password", "secret");
    app.click("account-save");
}

/// A draft written here, saved at `changed`.
fn here(world: &World, subject: &str, changed: i64) -> u64 {
    let mut draft = Draft::new(AccountId(1), "jo@gmx.de".to_owned());
    draft.to = vec![Mailbox::new("Max", "max@example.org")];
    subject.clone_into(&mut draft.subject);
    "Hallo Max".clone_into(&mut draft.text);
    let saved = world.mail_store().save_draft(None, &draft, changed);
    u64::try_from(saved.unwrap().unwrap().0).unwrap()
}

/// A draft that only the server has, with its content if `text` is given.
fn there(world: &World, subject: &str, received: i64, text: Option<&str>) -> MessageKey {
    let mut store = world.mail_store();
    let folder = store.folder(AccountId(1), FolderRole::Drafts, "Drafts");
    let folder = folder.unwrap();
    store.set_uidvalidity(folder.id, 7).unwrap();
    let new = NewMessage {
        uid: 4,
        envelope: Envelope {
            to: vec![Mailbox::new("", "kim@example.org")],
            subject: subject.to_owned(),
            received,
            ..Envelope::default()
        },
        flags: Flags::default(),
        preview: String::new(),
    };
    let key = store.save_messages(folder.id, &[new]).unwrap()[0].unwrap();
    if let Some(text) = text {
        let body = Body {
            text: Some(text.to_owned()),
            headers: Some(ReplyHeaders::default()),
            ..Body::default()
        };
        store.save_body(key, &body, &[], text).unwrap();
    }
    key
}

fn number(key: MessageKey) -> u64 {
    u64::try_from(key.0).unwrap()
}

/// The app with an address, on the page of drafts after `fill` put some there.
fn page<'a>(world: &World, cx: &'a mut TestAppContext, fill: impl FnOnce()) -> App<'a> {
    let mut app = world.start(cx);
    add(&mut app);
    fill();
    world.servers.tell(1, SyncState::UpToDate { mails: 0 });
    app.settle();
    app.click("nav-drafts");
    app
}

fn double_click(app: &mut App<'_>, id: (&'static str, u64)) {
    let position = app.cx.update(|window, _| window.find(id).bounds().center());
    let modifiers = Modifiers::none();
    app.cx.update(|window, cx| {
        for click_count in [1, 2] {
            let button = MouseButton::Left;
            let down = MouseDownEvent {
                button,
                position,
                modifiers,
                click_count,
                first_mouse: false,
            };
            window.dispatch_event(down.to_platform_input(), cx);
            let up = MouseUpEvent {
                button,
                position,
                modifiers,
                click_count,
            };
            window.dispatch_event(up.to_platform_input(), cx);
        }
    });
    app.settle();
}

#[gpui_kit::test]
fn the_newest_stands_on_top_wherever_it_was_written(cx: &mut TestAppContext) {
    let world = World::new();
    let mut server = None;
    let mut ids = (0, 0);
    let mut app = page(&world, cx, || {
        ids = (here(&world, "Alt", 10), here(&world, "Neu", 30));
        server = Some(there(&world, "Mitte", 20, Some("Vom Handy")));
    });
    let server = number(server.unwrap());

    let newest = app.top(("draft", ids.1));
    let middle = app.top(("server-draft", server));
    let oldest = app.top(("draft", ids.0));

    assert!(newest < middle && middle < oldest);
    assert!(app.shows("draft-none"));
}

#[gpui_kit::test]
fn a_click_previews_and_the_button_or_a_double_click_writes_on(cx: &mut TestAppContext) {
    let world = World::new();
    let mut id = 0;
    let mut app = page(&world, cx, || id = here(&world, "Plan", 10));

    app.click(("draft", id));
    assert!(app.shows("draft-preview") && !app.shows("composer"));
    app.click("draft-continue");
    assert!(app.shows("composer"));

    app.press("ctrl-w");
    app.click("nav-drafts");
    double_click(&mut app, ("draft", id));
    assert!(app.shows("composer"));
}

#[gpui_kit::test]
fn the_keys_move_open_and_discard(cx: &mut TestAppContext) {
    let world = World::new();
    let mut ids = (0, 0);
    let mut app = page(&world, cx, || {
        ids = (here(&world, "Oben", 20), here(&world, "Unten", 10));
    });

    app.click(("draft", ids.0));
    app.press("down");
    assert!(app.label(("draft", ids.1)).contains("Unten"));
    app.press("enter");
    assert!(app.shows("composer"));
    app.press("ctrl-w");

    app.click("nav-drafts");
    app.click(("draft", ids.0));
    app.press("delete");
    app.click("discard-no");
    assert!(app.shows(("draft", ids.0)));
    app.press("delete");
    app.click("discard-yes");

    assert!(!app.shows(("draft", ids.0)));
    // The neighbor is picked, and the keys go on.
    assert!(app.shows("draft-preview"));
    app.press("delete");
    app.click("discard-yes");
    assert!(app.shows("drafts-page") && !app.shows("drafts-list"));
    assert_eq!(world.mail_store().drafts().unwrap(), []);
}

#[gpui_kit::test]
fn a_draft_only_the_server_has_is_discarded_there_too(cx: &mut TestAppContext) {
    let world = World::new();
    let mut key = None;
    let mut app = page(&world, cx, || {
        key = Some(there(&world, "Weg", 10, Some("Vom Handy")));
    });
    let row = ("server-draft", number(key.unwrap()));

    app.click(row);
    app.click("draft-discard");
    app.click("discard-yes");

    assert!(!app.shows(row));
    let noted = world.mail_store().discarded_drafts().unwrap();
    let copy = ServerDraft {
        uid: 4,
        uidvalidity: 7,
    };
    assert_eq!(noted[0].copy, copy);
    assert_eq!(*world.servers.tidied.lock().unwrap(), 1);
}

#[gpui_kit::test]
fn content_that_is_not_there_yet_is_fetched_and_a_failure_can_be_retried(cx: &mut TestAppContext) {
    let world = World::new();
    *world.servers.load_fails.lock().unwrap() = Some(ConnectError::Lost.into());
    let mut key = None;
    let mut app = page(&world, cx, || key = Some(there(&world, "Später", 10, None)));
    let key = key.unwrap();

    app.click(("server-draft", number(key)));
    assert!(app.shows("draft-failed"));
    assert_eq!(*world.servers.loads.lock().unwrap(), [(1, key.0)]);

    *world.servers.load_fails.lock().unwrap() = None;
    let mut store = world.mail_store();
    let body = Body {
        text: Some("Jetzt da".to_owned()),
        headers: Some(ReplyHeaders::default()),
        ..Body::default()
    };
    store.save_body(key, &body, &[], "Jetzt da").unwrap();
    app.click("draft-again");

    assert!(app.shows("draft-preview"));
}
