//! What is done with mails: reading marks them, the tools, the keys and the right button move
//! them, and their files are saved.

use std::fs;

use clove_core::mail::{AccountId, Action, Attachment, Body, FolderRole, MessageKey};
use clove_sync::SyncError;
use gpui_kit::{Modifiers, MouseButton, TestAppContext, test::TestWindowExt as _};

use crate::{
    common::{App, World},
    reader::{arrives, open_inbox, pick, started},
};

/// The app with three mails in its inbox, the newest last in the returned list.
fn with_three<'a>(world: &World, cx: &'a mut TestAppContext) -> (App<'a>, [MessageKey; 3]) {
    let mut app = started(world, cx);
    let keys = [1, 2, 3].map(|uid| arrives(world, uid, Some("<p>Hallo</p>")));
    open_inbox(&mut app, world);
    (app, keys)
}

fn waiting(world: &World) -> Vec<Action> {
    let mut store = world.mail_store();
    let folder = store.folder(AccountId(1), FolderRole::Inbox, "INBOX");
    let pending = store.pending_actions(folder.unwrap().id).unwrap();
    pending.into_iter().map(|one| one.action).collect()
}

fn listed(world: &World) -> Vec<(MessageKey, bool)> {
    let mails = world.mail_store().inbox(i64::MAX).unwrap().into_iter();
    mails.map(|mail| (mail.key, mail.seen)).collect()
}

#[gpui_kit::test]
fn opening_a_mail_reads_it_and_u_takes_that_back(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, [_, _, newest]) = with_three(&world, cx);

    pick(&mut app, newest);
    assert_eq!(listed(&world)[0], (newest, true));
    assert_eq!(*world.servers.pushed.lock().unwrap(), [1]);

    app.press("u");

    assert_eq!(listed(&world)[0], (newest, false));
    assert_eq!(
        waiting(&world),
        [Action::SetSeen(true), Action::SetSeen(false)]
    );
}

#[gpui_kit::test]
fn moving_a_mail_picks_the_next_one_and_waits_for_the_server(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, [oldest, middle, newest]) = with_three(&world, cx);
    pick(&mut app, newest);

    app.press("delete");
    assert_eq!(listed(&world), [(middle, true), (oldest, false)]);
    app.click("tool-archive");

    assert_eq!(listed(&world), [(oldest, true)]);
    let moves: Vec<_> = waiting(&world)
        .into_iter()
        .filter(|action| action.moves())
        .collect();
    assert_eq!(moves, [Action::Trash, Action::Archive]);
    app.press("e");
    assert_eq!(listed(&world), []);
    assert!(app.shows("inbox-empty") && !app.shows("reader-mail"));
}

#[gpui_kit::test]
fn all_picked_mails_are_marked_and_moved_at_once(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, [oldest, middle, newest]) = with_three(&world, cx);
    pick(&mut app, newest);

    app.press("ctrl-a");
    app.press("u");
    let read = [(newest, true), (middle, true), (oldest, true)];
    assert_eq!(listed(&world), read);
    app.press("u");
    let unread = [(newest, false), (middle, false), (oldest, false)];
    assert_eq!(listed(&world), unread);

    app.press("e");
    assert_eq!(listed(&world), []);
    assert!(app.shows("inbox-empty"));
}

#[gpui_kit::test]
fn the_right_button_acts_on_its_row(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, [oldest, middle, newest]) = with_three(&world, cx);
    let row = ("mail", u64::try_from(middle.0).unwrap());
    let place = app
        .cx
        .update(|window, _| window.find(row).bounds().center());

    app.cx
        .simulate_mouse_down(place, MouseButton::Right, Modifiers::none());
    app.settle();
    // Down to "Archivieren".
    app.press("down");
    app.press("down");
    app.press("enter");

    assert_eq!(listed(&world), [(newest, false), (oldest, false)]);
    assert_eq!(waiting(&world), [Action::Archive]);
}

#[gpui_kit::test]
fn a_file_of_a_mail_is_saved_where_the_user_says(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    let key = arrives(&world, 1, None);
    let file = Attachment {
        name: "Rechnung.pdf".to_owned(),
        media_type: "application/pdf".to_owned(),
        size: 7,
        part: 2,
    };
    let body = Body {
        text: Some("Hallo".to_owned()),
        ..Body::default()
    };
    world
        .mail_store()
        .save_body(key, &body, &[file], "Hallo")
        .unwrap();
    open_inbox(&mut app, &world);
    pick(&mut app, key);
    let target = world.originals().with_file_name("saved.pdf");

    app.click(("save-file", 2_u64));
    let chosen = target.clone();
    app.cx.simulate_new_path_selection(|_| Some(chosen));
    app.settle();

    assert_eq!(fs::read(&target).unwrap(), b"content");
    let mark = format!("{}:Zone.Identifier", target.display());
    assert!(fs::read_to_string(mark).unwrap().contains("ZoneId=3"));
    assert_eq!(*world.servers.files_asked.lock().unwrap(), [(key.0, 2)]);
    assert!(app.shows("file-line"));

    *world.servers.file_fails.lock().unwrap() = Some(SyncError::Gone);
    fs::remove_file(&target).unwrap();
    app.click(("save-file", 2_u64));
    let chosen = target.clone();
    app.cx.simulate_new_path_selection(|_| Some(chosen));
    app.settle();
    assert!(!target.exists() && app.shows("file-line"));
}
