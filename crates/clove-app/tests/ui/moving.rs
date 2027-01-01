//! Picking several mails, moving them, taking that back, and changing folders.

use clove_core::mail::{AccountId, Action, FolderId, FolderRole, MessageKey};
use clove_store::{ListedFolder, MailStore};
use clove_sync::{ConnectError, FolderEdit, SyncError, SyncState};
use gpui_kit::{Modifiers, MouseButton, TestAppContext, test::TestWindowExt as _};

use crate::{
    common::{App, World},
    reader::{arrives, open_inbox, pick, started},
};

const ADDRESS: (&str, u64) = ("address", 1);

pub struct Folders {
    pub inbox: FolderId,
    bills: FolderId,
}

fn line(folder: FolderId) -> (&'static str, u64) {
    ("folder", u64::try_from(folder.0).unwrap())
}

fn row(key: MessageKey) -> (&'static str, u64) {
    ("mail", u64::try_from(key.0).unwrap())
}

fn listed_folder(name: &str, role: Option<FolderRole>) -> ListedFolder {
    ListedFolder {
        name: name.to_owned(),
        role,
        delimiter: Some("/".to_owned()),
        selectable: true,
    }
}

/// The app with three mails in its inbox, the newest last, the folder "Rechnungen", an
/// archive and a trash, with the address opened.
pub fn setup<'a>(world: &World, cx: &'a mut TestAppContext) -> (App<'a>, [MessageKey; 3], Folders) {
    let mut app = started(world, cx);
    let keys = [1, 2, 3].map(|uid| arrives(world, uid, Some("<p>Hallo</p>")));
    let mut store = world.mail_store();
    let account = AccountId(1);
    let there = [
        listed_folder("INBOX", Some(FolderRole::Inbox)),
        listed_folder("Archiv", Some(FolderRole::Archive)),
        listed_folder("Rechnungen", None),
        listed_folder("Trash", Some(FolderRole::Trash)),
    ];
    store.set_folders(account, &there).unwrap();
    let id = |store: &MailStore, name: &str| {
        let found = store.folders(account).unwrap();
        found.iter().find(|folder| folder.name == name).unwrap().id
    };
    let folders = Folders {
        inbox: id(&store, "INBOX"),
        bills: id(&store, "Rechnungen"),
    };
    world.servers.tell(1, SyncState::FoldersChanged);
    app.settle();
    open_inbox(&mut app, world);
    app.click(ADDRESS);
    (app, keys, folders)
}

fn in_folder(world: &World, folder: FolderId) -> Vec<MessageKey> {
    let mails = world.mail_store().folder_mails(folder).unwrap();
    mails.into_iter().map(|mail| mail.key).collect()
}

fn click_with(app: &mut App<'_>, key: MessageKey, held: Modifiers) {
    let middle = app
        .cx
        .update(|window, _| window.find(row(key)).bounds().center());
    app.cx.simulate_click(middle, held);
    app.settle();
}

#[gpui_kit::test]
fn shift_and_ctrl_pick_several_and_every_action_takes_them_all(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, [oldest, middle, newest], folders) = setup(&world, cx);
    pick(&mut app, newest);

    click_with(&mut app, oldest, Modifiers::shift());
    assert!(app.shows("selection"));
    click_with(&mut app, middle, Modifiers::control());
    app.press("delete");

    assert_eq!(in_folder(&world, folders.inbox), [middle]);
    assert!(!app.shows("selection") && app.shows("moved"));
    let waiting = world.mail_store().pending_actions(folders.inbox).unwrap();
    let trashed = waiting.iter().filter(|one| one.action == Action::Trash);
    assert_eq!(trashed.count(), 2);
}

#[gpui_kit::test]
fn a_move_can_be_taken_back_from_the_toast_and_with_ctrl_z(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, keys, folders) = setup(&world, cx);
    app.click(row(keys[2]));
    app.press("ctrl-a");

    app.press("e");
    assert_eq!(in_folder(&world, folders.inbox).len(), 0);
    app.click("undo-move");

    assert_eq!(in_folder(&world, folders.inbox).len(), 3);
    assert!(!app.shows("moved"));
    let waiting = world.mail_store().pending_actions(folders.inbox).unwrap();
    assert!(
        waiting.iter().all(|one| !one.action.moves()),
        "nothing to send"
    );
    app.press("ctrl-a");
    app.press("e");
    app.press("ctrl-z");
    assert_eq!(in_folder(&world, folders.inbox).len(), 3);
}

#[gpui_kit::test]
fn the_search_for_a_folder_moves_the_picked_mails_there(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, [_, _, newest], folders) = setup(&world, cx);
    pick(&mut app, newest);

    app.press("ctrl-shift-v");
    app.cx.simulate_input("rech");
    app.settle();
    app.press("enter");

    assert_eq!(in_folder(&world, folders.bills), [newest]);
    assert!(app.label("moved").contains("nach Rechnungen verschoben"));
}

#[gpui_kit::test]
fn the_search_takes_hostile_input_and_escape_moves_nothing(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, [_, _, newest], folders) = setup(&world, cx);
    pick(&mut app, newest);
    app.click("tool-move");

    app.cx.simulate_input("\"*%) OR \u{202e}");
    app.settle();
    assert!(app.shows("no-folder-found"));
    app.press("enter");
    app.press("escape");

    assert!(!app.shows("folder-search"));
    assert_eq!(in_folder(&world, folders.inbox).len(), 3);
}

#[gpui_kit::test]
fn mails_dragged_onto_a_folder_go_there(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, [oldest, middle, newest], folders) = setup(&world, cx);
    pick(&mut app, newest);
    click_with(&mut app, middle, Modifiers::control());
    let (from, to) = app.cx.update(|window, _| {
        let from = window.find(row(middle)).bounds().center();
        (from, window.find(line(folders.bills)).bounds().center())
    });

    app.cx
        .simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    app.cx
        .simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    app.cx
        .simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    app.settle();

    assert_eq!(in_folder(&world, folders.bills), [newest, middle]);
    assert_eq!(in_folder(&world, folders.inbox), [oldest]);
}

#[gpui_kit::test]
fn a_new_folder_is_checked_and_asked_of_the_server(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _, _) = setup(&world, cx);
    app.click(("folder-new", 1_u64));

    app.cx.simulate_input("Rechnungen");
    app.settle();
    app.press("enter");
    assert!(app.shows("folder-trouble"));
    app.replace("folder-name", "Büro");
    app.click("folder-yes");

    let edits = world.servers.edits.lock().unwrap().clone();
    assert_eq!(edits, [(1, FolderEdit::Create("B&APw-ro".to_owned()))]);
    assert!(!app.shows("folder-name"));
}

#[gpui_kit::test]
fn a_folder_is_deleted_only_after_the_question_and_a_refusal_is_shown(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _, folders) = setup(&world, cx);
    app.click(line(folders.bills));
    let refused = SyncError::Connect(ConnectError::Refused);
    *world.servers.edit_fails.lock().unwrap() = Some(refused);

    app.press("delete");
    assert!(world.servers.edits.lock().unwrap().is_empty());
    app.click("folder-yes");

    assert!(app.shows("folder-trouble"));
    let edits = world.servers.edits.lock().unwrap().clone();
    assert_eq!(edits, [(1, FolderEdit::Delete(folders.bills))]);
}

#[gpui_kit::test]
fn a_folder_with_a_use_is_not_renamed_or_deleted(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _, folders) = setup(&world, cx);
    app.click(line(folders.bills));

    // Up from the bills to the archive.
    app.press("up");
    app.press("delete");
    app.press("f2");

    assert!(!app.shows("folder-yes"));
    app.press("down");
    app.press("f2");
    assert!(app.shows("folder-name"));
}

#[gpui_kit::test]
fn boxes_pick_mails_with_the_mouse_alone(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, [oldest, middle, newest], folders) = setup(&world, cx);
    pick(&mut app, newest);

    app.click("picking");
    assert!(!app.shows("reader-mail") && !app.shows("selection"));
    app.click(row(oldest));
    assert!(app.shows("selection") && !app.shows("reader-mail"));
    app.click(row(middle));
    app.click(row(oldest));
    app.click("tool-archive");

    assert_eq!(in_folder(&world, folders.inbox), [newest, oldest]);
    // The boxes stay for the next round.
    assert!(app.shows("pick-all") && !app.shows("selection"));
}

#[gpui_kit::test]
fn the_box_above_ticks_all_and_clears_them_again(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, [oldest, ..], folders) = setup(&world, cx);
    app.click("picking");

    app.click("pick-all");
    assert!(app.shows("selection"));
    app.click("pick-all");
    assert!(!app.shows("selection"));
    app.click(row(oldest));
    app.click("pick-all");
    app.press("delete");

    assert_eq!(in_folder(&world, folders.inbox), []);
    assert!(!app.shows("pick-all") && app.shows("inbox-empty"));
}

#[gpui_kit::test]
fn space_ticks_a_box_and_escape_takes_the_boxes_away(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _, _) = setup(&world, cx);
    app.click("picking");

    app.press("down");
    assert!(!app.shows("selection") && !app.shows("reader-mail"));
    app.press("space");
    assert!(app.shows("selection"));
    app.press("escape");

    assert!(!app.shows("pick-all") && !app.shows("selection"));
}
