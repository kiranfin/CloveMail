//! Searching across addresses and folders, and looking through the open mail.

use clove_core::mail::{AccountId, Body, Envelope, Flags, FolderRole, Mailbox, MessageKey};
use clove_store::{ListedFolder, NewMessage};
use clove_sync::{ConnectError, SyncError, SyncState};
use gpui_kit::TestAppContext;

use crate::{
    common::{App, World},
    reader::{open_inbox, pick, started},
};

fn row(key: MessageKey) -> (&'static str, u64) {
    ("mail", u64::try_from(key.0).unwrap())
}

/// Puts a mail into the folder `name` of the first address.
fn mail(world: &World, name: &str, uid: u32, subject: &str, text: &str) -> MessageKey {
    let mut store = world.mail_store();
    let folders = store.folders(AccountId(1)).unwrap();
    let folder = folders
        .iter()
        .find(|folder| folder.name == name)
        .unwrap()
        .id;
    let new = NewMessage {
        uid,
        envelope: Envelope {
            from: Mailbox::new("Reisebüro Nordlicht", "info@nordlicht.example"),
            subject: subject.to_owned(),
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

/// The app with a mail in the inbox and one in the archive, both about Verona, and one
/// about something else.
fn setup<'a>(world: &World, cx: &'a mut TestAppContext) -> (App<'a>, [MessageKey; 3]) {
    let mut app = started(world, cx);
    let folder = |name: &str, role| ListedFolder {
        name: name.to_owned(),
        role: Some(role),
        delimiter: Some("/".to_owned()),
        selectable: true,
    };
    let there = [
        folder("INBOX", FolderRole::Inbox),
        folder("Archiv", FolderRole::Archive),
    ];
    world
        .mail_store()
        .set_folders(AccountId(1), &there)
        .unwrap();
    let keys = [
        mail(
            world,
            "INBOX",
            3,
            "Fahrkarten nach Verona",
            "In Verona hast du 20 Minuten. Verona ist schön.",
        ),
        mail(world, "Archiv", 2, "Fotos", "Bilder aus Verona"),
        mail(world, "INBOX", 1, "Abrechnung", "Deine Zahlen"),
    ];
    world.servers.tell(1, SyncState::FoldersChanged);
    app.settle();
    open_inbox(&mut app, world);
    (app, keys)
}

fn search(app: &mut App<'_>, words: &str) {
    app.press("ctrl-k");
    app.cx.simulate_input(words);
    app.settle();
}

fn listed(app: &mut App<'_>, keys: [MessageKey; 3]) -> [bool; 3] {
    keys.map(|key| app.shows(row(key)))
}

#[gpui_kit::test]
fn the_search_finds_mails_of_every_folder_while_typing(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, keys) = setup(&world, cx);
    assert!(app.shows("search") && !app.shows("search-field"));

    app.click("search");
    assert!(app.shows("search-hint"));
    app.cx.simulate_input("vero");
    app.settle();

    assert_eq!(listed(&mut app, keys), [true, true, false]);
    let address = app.accounts()[0].settings.name.clone();
    let said = app.label(row(keys[1]));
    assert!(said.contains(&format!("{address}, Archiv")), "{said}");
}

#[gpui_kit::test]
fn a_typed_filter_becomes_a_chip_and_can_be_taken_off(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, keys) = setup(&world, cx);

    search(&mut app, "ordner:archiv verona");

    assert!(app.shows(("chip", 0_usize)));
    assert_eq!(listed(&mut app, keys), [false, true, false]);
    app.click(("chip", 0_usize));
    assert!(!app.shows(("chip", 0_usize)));
    assert_eq!(listed(&mut app, keys), [true, true, false]);
}

#[gpui_kit::test]
fn nothing_found_is_said_and_hostile_input_breaks_nothing(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, keys) = setup(&world, cx);

    search(&mut app, "\" OR ( NEAR * : AND) von:\"");

    assert_eq!(listed(&mut app, keys), [false; 3]);
    assert!(app.shows("search-none") || app.shows("search-hint"));
    app.press("ctrl-a");
    app.cx.simulate_input(&"ä".repeat(5000));
    app.settle();
    assert!(app.shows("search-none"));
}

#[gpui_kit::test]
fn escape_goes_back_to_what_was_listed(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, keys) = setup(&world, cx);
    search(&mut app, "verona");

    app.press("escape");

    assert!(!app.shows("search-field"));
    assert_eq!(listed(&mut app, keys), [true, false, true]);
}

#[gpui_kit::test]
fn a_result_is_picked_with_the_arrows_and_stays_after_it_was_archived(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, keys) = setup(&world, cx);
    search(&mut app, "verona");

    app.press("down");
    assert!(app.shows("reader-mail"));
    app.press("enter");
    app.press("e");

    assert_eq!(listed(&mut app, keys), [true, true, false]);
    assert!(app.label(row(keys[0])).contains("Archiv"));
}

#[gpui_kit::test]
fn the_server_is_asked_on_a_click_and_its_finds_are_added(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, keys) = setup(&world, cx);
    *world.servers.server_finds.lock().unwrap() = vec![keys[2]];
    search(&mut app, "verona");
    assert!(world.servers.searched.lock().unwrap().is_empty());

    app.click("search-server");

    assert_eq!(*world.servers.searched.lock().unwrap(), [1]);
    assert_eq!(listed(&mut app, keys), [true; 3]);
    assert!(!app.shows("search-server"));
}

#[gpui_kit::test]
fn a_server_that_cannot_be_asked_is_said_and_can_be_asked_again(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _) = setup(&world, cx);
    *world.servers.search_fails.lock().unwrap() = Some(SyncError::Connect(ConnectError::Lost));
    search(&mut app, "verona");

    app.click("search-server");

    assert!(app.shows("search-server-line") && app.shows("search-server"));
}

#[gpui_kit::test]
fn the_open_mail_is_looked_through_with_ctrl_f(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, keys) = setup(&world, cx);
    pick(&mut app, keys[0]);

    app.press("ctrl-f");
    app.cx.simulate_input("VERONA");
    app.settle();
    assert_eq!(app.label("find-count"), "1 von 3");
    app.press("enter");
    assert_eq!(app.label("find-count"), "2 von 3");
    app.press("shift-enter");
    app.press("shift-enter");
    assert_eq!(app.label("find-count"), "3 von 3");
    app.click("find-next");
    assert_eq!(app.label("find-count"), "1 von 3");
    app.press("ctrl-a");
    app.cx.simulate_input("nirgends");
    app.settle();
    assert_eq!(app.label("find-count"), "Kein Treffer");
    app.press("escape");

    assert!(!app.shows("find-bar"));
}

#[gpui_kit::test]
fn ctrl_f_without_a_mail_does_nothing(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _) = setup(&world, cx);

    app.press("ctrl-f");

    assert!(!app.shows("find-bar"));
}

#[gpui_kit::test]
fn a_long_mail_scrolls_inside_the_window_to_the_match(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _) = setup(&world, cx);
    let lines = "Eine Zeile zum Lesen.\n\n".repeat(200) + "Ganz unten steht Verona.";
    let long = mail(&world, "INBOX", 4, "Lange Mail", &lines);
    world.servers.tell(1, SyncState::FoldersChanged);
    app.settle();
    pick(&mut app, long);
    let scroll = ("reader-scroll", u64::try_from(long.0).unwrap());
    // The mail scrolls in its place and does not make the page taller.
    assert!(app.height(scroll) < app.height("reader-mail"));
    let above = app.top("reader-mail");

    app.press("ctrl-f");
    app.cx.simulate_input("verona");
    app.settle();

    assert!(app.top("reader-mail") < above);
}
