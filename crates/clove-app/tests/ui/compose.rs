//! Writing a mail: saving while typing, closing and reopening, the server copy and
//! throwing drafts away.

use std::time::Duration;

use clove_core::compose::Draft;
use clove_sync::{ConnectError, DraftUpload};
use gpui_kit::TestAppContext;

use crate::common::{App, World};

fn add(app: &mut App<'_>, address: &str) {
    app.click("add-address");
    app.type_into("account-address", address);
    app.type_into("account-password", "secret");
    app.click("account-save");
}

/// A running app with one address.
fn started<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");
    app
}

fn write(app: &mut App<'_>) {
    app.click("new-mail");
    app.type_into("compose-to", "Max <max@example.org>, kim@ex");
    app.type_into("compose-subject", "Holiday");
    app.type_into("compose-text", "See you");
}

fn drafts(world: &World) -> Vec<Draft> {
    let saved = world.mail_store().drafts().unwrap();
    saved.into_iter().map(|one| one.draft).collect()
}

fn later(app: &mut App<'_>, seconds: u64) {
    app.cx
        .executor()
        .advance_clock(Duration::from_secs(seconds));
    app.settle();
}

fn uploads(world: &World) -> usize {
    world.servers.uploads.lock().unwrap().len()
}

#[gpui_kit::test]
fn there_is_no_new_mail_without_an_address(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    app.press("ctrl-n");
    app.click("new-mail");

    assert!(!app.shows("composer"));
}

#[gpui_kit::test]
fn what_is_typed_is_there_after_the_app_was_killed(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    write(&mut app);
    later(&mut app, 2);

    // Without closing anything, as after a crash.
    let mut next = world.start(cx);

    let draft = drafts(&world).remove(0);
    assert_eq!(draft.from, "jo@gmx.de");
    assert_eq!(draft.to[0].address(), "max@example.org");
    assert_eq!(draft.to[1].address(), "kim@ex", "half typed is kept");
    assert_eq!(draft.text, "See you");
    assert_eq!(draft.cursor, 7);

    next.click("nav-drafts");
    next.click(("draft", 1_u64));
    next.click("draft-continue");
    assert!(next.shows("composer"));
    next.type_into("compose-text", " soon");
    later(&mut next, 2);
    assert_eq!(drafts(&world)[0].text, "See you soon");
    assert_eq!(drafts(&world)[0].subject, "Holiday");
}

#[gpui_kit::test]
fn closing_saves_and_sends_the_server_copy_and_an_empty_mail_is_not_kept(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);

    app.press("ctrl-n");
    assert!(app.shows("composer"));
    app.press("ctrl-w");
    assert!(!app.shows("composer") && !app.shows("nav-drafts"));
    assert_eq!(drafts(&world).len(), 0);

    write(&mut app);
    app.press("ctrl-w");

    assert!(!app.shows("composer") && app.shows("nav-drafts"));
    assert_eq!(drafts(&world).len(), 1);
    assert_eq!(uploads(&world), 1);
}

#[gpui_kit::test]
fn while_writing_the_server_copy_is_renewed_at_most_once_a_minute(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    write(&mut app);
    assert_eq!(uploads(&world), 0);

    later(&mut app, 60);
    assert_eq!(uploads(&world), 1);
    later(&mut app, 120);
    assert_eq!(uploads(&world), 1, "nothing changed");
    app.type_into("compose-text", "!");
    later(&mut app, 30);
    assert_eq!(uploads(&world), 1);
    later(&mut app, 30);
    assert_eq!(uploads(&world), 2);
}

#[gpui_kit::test]
fn a_failed_or_doubled_server_copy_is_said(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    *world.servers.upload_outcome.lock().unwrap() = Some(Err(ConnectError::Lost.into()));
    write(&mut app);
    later(&mut app, 60);
    assert!(app.shows("draft-state") && !app.shows("draft-note"));

    *world.servers.upload_outcome.lock().unwrap() = Some(Ok(DraftUpload::KeptBoth));
    app.press("ctrl-w");

    assert!(app.shows("draft-note"));
    later(&mut app, 10);
    assert!(!app.shows("draft-note"));
}

#[gpui_kit::test]
fn discarding_asks_first_and_removes_the_server_copy(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    write(&mut app);
    later(&mut app, 2);

    app.click("tool-discard");
    app.click("discard-no");
    assert!(app.shows("composer"));
    app.click("tool-discard");
    app.click("discard-yes");

    assert!(!app.shows("composer"));
    assert_eq!(drafts(&world).len(), 0);
    assert_eq!(*world.servers.tidied.lock().unwrap(), 1);
}

#[gpui_kit::test]
fn a_draft_is_discarded_from_the_list(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    write(&mut app);
    app.press("ctrl-w");
    app.click("nav-drafts");

    app.click(("draft", 1_u64));
    app.click("draft-discard");
    app.click("discard-yes");

    assert!(app.shows("drafts-page") && !app.shows(("draft", 1_u64)));
    assert_eq!(drafts(&world).len(), 0);
}

#[gpui_kit::test]
fn a_new_mail_comes_from_the_picked_address_and_later_the_last_one(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    add(&mut app, "jo@web.de");

    app.click(("address", 2_u64));
    write(&mut app);
    app.press("ctrl-w");
    assert_eq!(drafts(&world)[0].from, "jo@web.de");

    app.click("nav-start");
    app.press("ctrl-n");
    app.type_into("compose-subject", "Second");
    app.click("compose-from");
    app.press("down");
    app.press("enter");
    later(&mut app, 2);
    assert_eq!(drafts(&world)[0].from, "jo@gmx.de");
    app.press("ctrl-w");

    assert_eq!(world.saved_settings().last_sender, Some(1));
}

#[gpui_kit::test]
fn the_format_buttons_write_markdown_and_the_preview_shows_it(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    app.click("new-mail");
    app.type_into("compose-text", "Hi");
    app.press("ctrl-a");

    app.click("format-bold");
    later(&mut app, 2);
    assert_eq!(drafts(&world)[0].text, "**Hi**");

    app.click("format-preview");
    assert!(app.shows("compose-preview") && !app.shows("compose-text"));
    app.click("format-preview");
    assert!(app.shows("compose-text"));
}

#[gpui_kit::test]
fn tabs_hold_several_mails_and_leave_with_their_address(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    write(&mut app);
    app.press("ctrl-n");
    app.type_into("compose-subject", "Other");

    app.click("nav-inbox");
    assert!(!app.shows("composer") && app.shows("tabs"));
    app.click(("tab", 0_u64));
    assert!(app.shows("composer"));

    app.edit(1);
    app.click("account-remove");
    app.click("remove-confirm");

    assert!(!app.shows("composer") && !app.shows("tabs"));
}

#[gpui_kit::test]
fn closing_the_window_writes_what_was_just_typed(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    app.click("new-mail");
    app.click("compose-subject");
    app.cx.simulate_input("Last words");

    assert!(app.cx.simulate_close());

    assert_eq!(drafts(&world)[0].subject, "Last words");
}
