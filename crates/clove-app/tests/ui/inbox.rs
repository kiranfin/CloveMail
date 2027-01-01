//! The bundled inbox: its states, the address filter and how the list is moved through.

use clove_core::mail::{AccountId, Envelope, Flags, FolderRole, Mailbox};
use clove_store::NewMessage;
use clove_sync::{ConnectError, SyncState};
use gpui_kit::{
    Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext, test::TestWindowExt as _,
};

use crate::common::{App, World};

fn add(app: &mut App<'_>, address: &str) {
    app.click("add-address");
    app.type_into("account-address", address);
    app.type_into("account-password", "secret");
    app.click("account-save");
}

/// Puts mails into the inbox of an account, as the sync would. A higher number is newer.
fn fetch(world: &World, account: i64, numbers: std::ops::RangeInclusive<u32>) {
    let mut store = world.mail_store();
    let folder = store.folder(AccountId(account), FolderRole::Inbox, "INBOX");
    let mails: Vec<_> = numbers
        .map(|uid| NewMessage {
            uid,
            envelope: Envelope {
                from: Mailbox::new("Max", "max@example.org"),
                subject: format!("Mail {uid}"),
                received: i64::from(uid),
                ..Envelope::default()
            },
            flags: Flags::default(),
            preview: String::new(),
        })
        .collect();
    store.save_messages(folder.unwrap().id, &mails).unwrap();
}

fn up_to_date(app: &mut App<'_>, world: &World, account: i64) {
    world
        .servers
        .tell(account, SyncState::UpToDate { mails: 1 });
    app.settle();
}

#[gpui_kit::test]
fn without_an_address_the_inbox_offers_to_add_one(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    app.click("nav-inbox");

    assert!(app.shows("inbox-no-address"));
    app.click("inbox-add");
    assert!(app.shows("account-save"));
}

#[gpui_kit::test]
fn the_inbox_says_that_it_loads_and_then_that_it_is_empty(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");

    app.click("nav-inbox");
    assert!(app.shows("inbox-loading"));

    up_to_date(&mut app, &world, 1);
    assert!(app.shows("inbox-empty") && app.shows("reader-none"));
}

#[gpui_kit::test]
fn a_failed_fetch_is_said_with_and_without_mails(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");
    app.click("nav-inbox");
    let lost = SyncState::Failed(ConnectError::Lost.into());

    world.servers.tell(1, lost);
    app.settle();
    assert!(app.shows("inbox-unfetched"));

    fetch(&world, 1, 1..=1);
    world.servers.tell(1, lost);
    app.settle();
    assert!(app.shows(("mail", 1_u64)) && app.shows("inbox-trouble"));
}

#[gpui_kit::test]
fn a_row_marks_its_address_only_among_mails_of_several(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");
    fetch(&world, 1, 1..=1);
    up_to_date(&mut app, &world, 1);
    app.click("nav-inbox");
    assert!(app.shows(("mail", 1_u64)) && !app.shows("avatar-address"));

    add(&mut app, "jo@web.de");
    app.click("nav-inbox");
    assert!(app.shows("avatar-address"));

    app.click(("address", 1_u64));
    assert!(app.shows(("mail", 1_u64)) && !app.shows("avatar-address"));
}

#[gpui_kit::test]
fn mails_of_all_addresses_are_listed_newest_first_and_narrowed_by_one(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");
    add(&mut app, "jo@web.de");
    fetch(&world, 1, 1..=1);
    fetch(&world, 2, 2..=2);
    up_to_date(&mut app, &world, 2);

    app.click("nav-inbox");
    assert!(app.top(("mail", 2_u64)) < app.top(("mail", 1_u64)));
    assert!(app.label("nav-inbox").ends_with(", 2"));
    let said = app.label(("mail", 1_u64));
    assert!(said.starts_with("Ungelesen, Max, Mail 1, "), "{said}");
    assert!(said.ends_with("jo@gmx.de"), "{said}");

    app.click(("address", 1_u64));
    assert!(app.shows(("mail", 1_u64)) && !app.shows(("mail", 2_u64)));

    app.click("nav-inbox");
    assert!(app.shows(("mail", 2_u64)));
    app.click("nav-start");
    assert!(app.shows("start-page") && !app.shows("inbox-page"));
}

#[gpui_kit::test]
fn a_removed_address_takes_its_mails_off_the_list(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");
    fetch(&world, 1, 1..=1);
    up_to_date(&mut app, &world, 1);
    app.click(("address", 1_u64));
    assert!(app.shows(("mail", 1_u64)));

    app.edit(1);
    app.click("account-remove");
    app.click("remove-confirm");

    assert!(app.shows("inbox-no-address") && !app.shows(("mail", 1_u64)));
}

#[gpui_kit::test]
fn a_second_click_closes_the_mail_and_the_keys_go_on_from_it(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");
    fetch(&world, 1, 1..=3);
    up_to_date(&mut app, &world, 1);
    app.click("nav-inbox");

    app.click(("mail", 2_u64));
    assert!(!app.shows("reader-none"));
    app.click(("mail", 2_u64));
    assert!(app.shows("reader-none"));

    app.press("down");
    assert!(!app.shows("reader-none"));
    // Newest first, so the one below the second mail is the first.
    app.click(("mail", 1_u64));
    assert!(app.shows("reader-none"));

    app.click(("mail", 1_u64));
    app.press("escape");
    assert!(app.shows("reader-none"));
}

#[gpui_kit::test]
fn a_double_click_opens_a_mail_and_keeps_it_open(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");
    fetch(&world, 1, 1..=1);
    up_to_date(&mut app, &world, 1);
    app.click("nav-inbox");

    let row = ("mail", 1_u64);
    let middle = app
        .cx
        .update(|window, _| window.find(row).bounds().center());
    for click_count in [1, 2] {
        app.cx.simulate_event(MouseDownEvent {
            position: middle,
            button: MouseButton::Left,
            modifiers: Modifiers::none(),
            click_count,
            first_mouse: false,
        });
        app.cx.simulate_event(MouseUpEvent {
            position: middle,
            button: MouseButton::Left,
            modifiers: Modifiers::none(),
            click_count,
        });
        app.settle();
    }

    assert!(!app.shows("reader-none"));
}

#[gpui_kit::test]
fn a_long_list_draws_only_what_is_seen_and_keys_move_through_it(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");
    fetch(&world, 1, 1..=2000);
    up_to_date(&mut app, &world, 1);
    app.click("nav-inbox");
    // Numbers in the database count up with the mails, so the newest has the highest.
    let (newest, oldest) = (("mail", 2000_u64), ("mail", 1_u64));
    assert!(app.shows(newest) && !app.shows(oldest));

    app.click(newest);
    assert!(
        app.shows("reader-failed"),
        "there is nothing to fetch it from"
    );
    app.press("end");
    assert!(app.shows(oldest) && !app.shows(newest));
    app.press("home");
    assert!(app.shows(newest));
}
