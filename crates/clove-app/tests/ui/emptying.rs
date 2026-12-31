//! Emptying the trash from the side panel, from above its list and from the settings, and
//! switching on that it empties itself.

use clove_core::mail::{AccountId, EveryUnit, FolderId, FolderRole};
use clove_sync::{ConnectError, FolderEdit, SyncError, SyncState};
use gpui_kit::{Modifiers, MouseButton, TestAppContext};

use crate::{
    common::{App, World},
    folders::{ADDRESS, add, arrow, folders, mail, put},
};

const THERE: [(&str, Option<FolderRole>); 3] = [
    ("INBOX", Some(FolderRole::Inbox)),
    ("Papierkorb", Some(FolderRole::Trash)),
    ("Reisen", None),
];

/// An address with two mails in its trash, opened in the side panel. Returns the folders.
fn with_trash(app: &mut App<'_>, world: &World) -> Vec<u64> {
    add(app);
    let ids = folders(app, world, &THERE);
    put(app, world, ids[1], &[mail(1, "eins"), mail(2, "zwei")]);
    app.click(arrow(ADDRESS));
    ids
}

fn edits(world: &World) -> Vec<(i64, FolderEdit)> {
    world.servers.edits.lock().unwrap().clone()
}

fn emptied(folder: u64) -> Vec<(i64, FolderEdit)> {
    let folder = FolderId(i64::try_from(folder).unwrap());
    vec![(1, FolderEdit::Empty(folder))]
}

#[gpui_kit::test]
fn the_button_above_the_trash_asks_first(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    let ids = with_trash(&mut app, &world);
    app.click(("folder", ids[1]));

    app.click("trash-empty");
    app.click("folder-no");
    assert!(edits(&world).is_empty() && !app.shows("folder-yes"));

    app.click("trash-empty");
    app.click("folder-yes");

    assert_eq!(edits(&world), emptied(ids[1]));
    assert!(!app.shows("folder-yes"));
}

#[gpui_kit::test]
fn the_menu_of_the_trash_empties_it_and_escape_takes_it_back(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    let ids = with_trash(&mut app, &world);
    let middle = app
        .cx
        .update(|window, _| gpui_kit::test::TestWindowExt::find(window, ("folder", ids[1])))
        .bounds()
        .center();
    app.cx
        .simulate_mouse_down(middle, MouseButton::Right, Modifiers::none());
    app.settle();
    app.press("down");
    app.press("enter");

    assert!(app.shows("folder-yes"));
    app.press("escape");
    assert!(!app.shows("folder-yes") && edits(&world).is_empty());
}

#[gpui_kit::test]
fn without_a_connection_the_question_stays_and_says_why(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    let ids = with_trash(&mut app, &world);
    *world.servers.edit_fails.lock().unwrap() = Some(SyncError::Connect(ConnectError::Lost));
    app.click(("folder", ids[1]));
    app.click("trash-empty");

    app.click("folder-yes");

    assert!(app.shows("folder-trouble") && app.shows("folder-yes"));
}

#[gpui_kit::test]
fn the_settings_switch_it_on_with_a_number_and_a_unit(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    with_trash(&mut app, &world);
    let set = || world.mail_store().emptying(AccountId(1)).unwrap();
    app.press("ctrl-,");
    app.click("section-trash");
    assert!(!set().enabled);

    app.click(("trash-auto", 1_u64));
    app.replace("trash-number", "2");
    app.click(("trash-unit", 1_usize));

    let chosen = set();
    assert!(chosen.enabled);
    assert_eq!(
        (chosen.every.count(), chosen.every.unit()),
        (2, EveryUnit::Weeks)
    );

    app.replace("trash-number", "0");
    assert!(app.shows("trash-limits"));
    assert_eq!(set().every.count(), 2);
}

#[gpui_kit::test]
fn emptying_now_from_the_settings_returns_to_them(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    let ids = with_trash(&mut app, &world);
    app.press("ctrl-,");
    app.click("section-trash");

    app.click(("trash-now", 1_u64));
    app.click("folder-yes");

    assert_eq!(edits(&world), emptied(ids[1]));
    assert!(app.shows("settings-page") && !app.shows("folder-yes"));
}

#[gpui_kit::test]
fn another_trash_is_told_of_once(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    let ids = with_trash(&mut app, &world);
    let every = clove_core::mail::EmptyEvery::default();
    let mut store = world.mail_store();
    store.set_emptying(AccountId(1), every, true, 0).unwrap();
    let other = FolderId(i64::try_from(ids[2]).unwrap());
    let trash = Some(FolderRole::Trash);
    store.choose_role(AccountId(1), other, trash).unwrap();

    world.servers.tell(1, SyncState::FoldersChanged);
    app.cx.run_until_parked();

    assert!(app.shows("draft-note"));
}
