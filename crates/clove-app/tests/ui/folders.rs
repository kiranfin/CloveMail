//! The folders of an address in the side panel, and their pages.

use clove_core::mail::{AccountId, Action, Envelope, Flags, FolderId, FolderRole, Mailbox};
use clove_store::{ListedFolder, NewMessage};
use clove_sync::{ConnectError, SyncError, SyncState};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{ElementId, TestAppContext};

use crate::common::{App, World};

pub const ADDRESS: (&str, u64) = ("address", 1);

pub fn add(app: &mut App<'_>) {
    app.click("add-address");
    app.type_into("account-address", "jo@gmx.de");
    app.type_into("account-password", "secret");
    app.click("account-save");
}

/// The arrow of the address, or of a folder.
pub fn arrow(entry: (&'static str, u64)) -> ElementId {
    (ElementId::from(entry), "fold").into()
}

fn listed(name: &str, role: Option<FolderRole>) -> ListedFolder {
    ListedFolder {
        name: name.to_owned(),
        role,
        delimiter: Some("/".to_owned()),
        selectable: true,
    }
}

pub fn mail(uid: u32, subject: &str) -> NewMessage {
    NewMessage {
        uid,
        envelope: Envelope {
            from: Mailbox::new("Max", "max@example.org"),
            to: vec![Mailbox::new("Anna", "anna@example.org")],
            subject: subject.to_owned(),
            received: i64::from(uid),
            ..Envelope::default()
        },
        flags: Flags::default(),
        preview: String::new(),
    }
}

/// Puts the folders into the database, as the sync would, and says so. Returns the ids in
/// the order of the names.
pub fn folders(app: &mut App<'_>, world: &World, names: &[(&str, Option<FolderRole>)]) -> Vec<u64> {
    let mut store = world.mail_store();
    let account = AccountId(1);
    let there: Vec<_> = names.iter().map(|&(n, role)| listed(n, role)).collect();
    store.set_folders(account, &there).unwrap();
    let found = store.folders(account).unwrap();
    let ids = names.iter().map(|(name, _)| {
        let folder = found.iter().find(|folder| folder.name == *name);
        u64::try_from(folder.unwrap().id.0).unwrap()
    });
    let ids = ids.collect();
    world.servers.tell(1, SyncState::FoldersChanged);
    app.settle();
    ids
}

pub fn put(app: &mut App<'_>, world: &World, folder: u64, mails: &[NewMessage]) {
    let id = FolderId(i64::try_from(folder).unwrap());
    world.mail_store().save_messages(id, mails).unwrap();
    world.servers.tell(1, SyncState::FoldersChanged);
    app.settle();
}

const USUAL: [(&str, Option<FolderRole>); 5] = [
    ("INBOX", Some(FolderRole::Inbox)),
    ("Archiv", Some(FolderRole::Archive)),
    ("Reisen", None),
    ("Reisen/Italien", None),
    ("Sent", Some(FolderRole::Sent)),
];

#[gpui_kit::test]
fn an_address_opens_to_its_folders_and_a_folder_to_what_is_below(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app);
    let ids = folders(&mut app, &world, &USUAL);
    let (archive, travel, italy) = (("folder", ids[1]), ("folder", ids[2]), ("folder", ids[3]));
    assert!(!app.shows(archive));

    app.click(arrow(ADDRESS));

    assert!(app.shows(archive) && app.shows(travel) && !app.shows(italy));
    assert!(app.top(("folder", ids[0])) < app.top(("folder", ids[4])));
    assert!(app.top(archive) < app.top(travel));
    app.click(arrow(travel));
    assert!(app.shows(italy));
    app.click(arrow(ADDRESS));
    assert!(!app.shows(archive));
}

#[gpui_kit::test]
fn a_second_click_on_an_address_closes_its_folders(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app);
    let ids = folders(&mut app, &world, &USUAL);
    let (inbox, archive) = (("folder", ids[0]), ("folder", ids[1]));

    app.click(ADDRESS);
    // The inbox line leads to the same mails and closes nothing.
    app.click(inbox);
    assert!(app.shows(archive));
    app.click(ADDRESS);

    assert!(!app.shows(archive));
    app.click(ADDRESS);
    assert!(app.shows(archive));
}

#[gpui_kit::test]
fn what_is_closed_folds_away_and_is_gone_after(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app);
    let ids = folders(&mut app, &world, &USUAL);
    let (travel, italy) = (("folder", ids[2]), ("folder", ids[3]));
    app.click(arrow(ADDRESS));
    app.click(arrow(travel));

    // Clicks and draws one frame, without waiting for anything to end.
    for (closed, below) in [(travel, italy), (ADDRESS, travel)] {
        app.cx.update(|window, cx| window.click(arrow(closed), cx));
        app.cx.run_until_parked();
        assert!(app.shows(below), "it is still on its way out");
        app.settle();
        assert!(!app.shows(below));
    }
}

#[gpui_kit::test]
fn an_address_with_a_name_still_says_which_one_it_is(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app);
    let ids = folders(&mut app, &world, &USUAL);
    app.click(arrow(ADDRESS));
    assert_eq!(app.label(ADDRESS), "jo@gmx.de");
    let folder = app.height(("folder", ids[0]));
    assert!((app.height(ADDRESS) - folder).abs() < 0.5);

    app.edit(1);
    app.replace("account-name", "Privat");
    app.click("account-save");

    assert_eq!(app.label(ADDRESS), "Privat, jo@gmx.de");
    assert!(app.height(ADDRESS) > folder);
    let below = app.top(ADDRESS) + app.height(ADDRESS);
    assert!(app.top(("folder", ids[0])) >= below);
}

#[gpui_kit::test]
fn an_address_stands_apart_from_the_folders_of_the_one_before(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app);
    app.click("add-address");
    app.type_into("account-address", "jo@web.de");
    app.type_into("account-password", "secret");
    app.click("account-save");
    let ids = folders(&mut app, &world, &USUAL);
    app.click(arrow(ADDRESS));

    let last = ("folder-new", 1_u64);
    let gap = app.top(("address", 2_u64)) - app.top(last) - app.height(last);
    let usual = app.top(("folder", ids[0])) - app.top(ADDRESS) - app.height(ADDRESS);
    assert!(gap > usual + 8., "{gap} {usual}");
}

#[gpui_kit::test]
fn a_folder_page_loads_then_lists_its_mails_and_counts_the_unread(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app);
    let ids = folders(&mut app, &world, &USUAL);
    app.click(ADDRESS);
    *world.servers.hold_check.lock().unwrap() = true;

    app.click(("folder", ids[2]));

    assert!(app.shows("inbox-loading"));
    let checked = world.servers.checked.lock().unwrap().clone();
    assert_eq!(checked, [(1, i64::try_from(ids[2]).unwrap())]);
    put(&mut app, &world, ids[2], &[mail(1, "Verona")]);
    let done = world.servers.held_check.lock().unwrap().take();
    done.unwrap().send(Ok(())).unwrap();
    app.settle();
    assert!(app.shows(("mail", 1_u64)) && !app.shows("inbox-loading"));
    assert!(app.label(("folder", ids[2])).ends_with(", 1"));
}

#[gpui_kit::test]
fn an_empty_folder_says_so_and_a_failed_look_can_be_tried_again(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app);
    let ids = folders(&mut app, &world, &USUAL);
    app.click(ADDRESS);
    let lost = SyncError::Connect(ConnectError::Lost);
    *world.servers.check_fails.lock().unwrap() = Some(lost);

    app.click(("folder", ids[1]));

    assert!(app.shows("folder-failed"));
    *world.servers.check_fails.lock().unwrap() = None;
    app.click("folder-again");
    assert!(app.shows("folder-empty"));
}

#[gpui_kit::test]
fn a_mail_in_the_archive_cannot_be_archived_but_thrown_away(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app);
    let ids = folders(&mut app, &world, &USUAL);
    put(&mut app, &world, ids[1], &[mail(1, "alt")]);
    app.click(ADDRESS);
    app.click(("folder", ids[1]));
    app.click(("mail", 1_u64));

    app.press("e");
    assert!(app.shows(("mail", 1_u64)));

    app.press("delete");
    assert!(!app.shows(("mail", 1_u64)));
    let store = world.mail_store();
    let folder = FolderId(i64::try_from(ids[1]).unwrap());
    let waiting = store.pending_actions(folder).unwrap();
    let moved: Vec<_> = waiting.iter().map(|pending| pending.action).collect();
    assert_eq!(moved, [Action::Trash]);
    let checked = world.servers.checked.lock().unwrap().len();
    assert_eq!(checked, 2, "once on opening, once for the move");
}

#[gpui_kit::test]
fn the_sent_folder_says_whom_a_mail_went_to(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app);
    let ids = folders(&mut app, &world, &USUAL);
    put(&mut app, &world, ids[4], &[mail(1, "hin")]);
    app.click(ADDRESS);

    app.click(("folder", ids[4]));

    assert!(app.label(("mail", 1_u64)).contains("An: Anna"));
    assert!(world.servers.checked.lock().unwrap().is_empty());
}

#[gpui_kit::test]
fn a_folder_that_is_gone_gives_way_to_the_inbox(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app);
    let ids = folders(&mut app, &world, &USUAL);
    app.click(ADDRESS);
    app.click(("folder", ids[2]));

    folders(&mut app, &world, &USUAL[..2]);

    assert!(!app.shows(("folder", ids[2])));
    assert!(app.label(("folder", ids[0])).starts_with("Eingang"));
    assert!(!app.shows("folder-empty"));
}

#[gpui_kit::test]
fn the_folders_are_walked_and_opened_with_the_keyboard(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app);
    let ids = folders(&mut app, &world, &USUAL);
    // A click gives the list the keyboard.
    app.click(ADDRESS);

    // From the inbox past the sent mails and the archive to the travels.
    app.press("down down down");
    app.press("right");
    app.press("down");
    app.press("enter");

    assert!(app.label(("folder", ids[3])).starts_with("Italien"));
    let checked = world.servers.checked.lock().unwrap().clone();
    assert_eq!(checked, [(1, i64::try_from(ids[3]).unwrap())]);
}

#[gpui_kit::test]
fn only_the_folders_on_screen_are_drawn(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app);
    let names: Vec<_> = (0..200).map(|i| format!("Ordner {i:03}")).collect();
    let mut there = vec![("INBOX", Some(FolderRole::Inbox))];
    there.extend(names.iter().map(|name| (name.as_str(), None)));
    let ids = folders(&mut app, &world, &there);

    app.click(ADDRESS);

    assert!(app.shows(("folder", ids[1])));
    assert!(!app.shows(("folder", ids[200])));
}

#[gpui_kit::test]
fn an_address_without_folders_says_that_they_are_on_the_way(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app);

    app.click(ADDRESS);

    assert!(app.shows(("folder-note", 1_u64)));
}
