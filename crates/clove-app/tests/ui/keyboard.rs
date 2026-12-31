//! The app without a mouse: the keys of the window, the areas F6 goes through, and that the
//! keyboard never gets lost.

use clove_core::mail::{AccountId, MessageKey};
use gpui_kit::TestAppContext;

use crate::{
    common::{App, World},
    moving::setup,
    reader::{arrives, open_inbox, pick, started},
};

const LINKED: &str = "<p>Hallo <a href=\"https://example.org/bill\">hier</a></p>";

/// The app with two mails in its inbox, the newer one last.
fn with_two<'a>(world: &World, cx: &'a mut TestAppContext) -> (App<'a>, [MessageKey; 2]) {
    let mut app = started(world, cx);
    let keys = [1, 2].map(|uid| arrives(world, uid, Some(LINKED)));
    open_inbox(&mut app, world);
    (app, keys)
}

fn mails_left(world: &World) -> usize {
    world.mail_store().inbox(i64::MAX).unwrap().len()
}

#[gpui_kit::test]
fn f1_shows_all_keys_and_the_keys_go_on_after_it(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    app.press("f1");
    assert!(app.shows("keys-overview"));
    app.press("escape");
    assert!(!app.shows("keys-overview"));

    app.press("f1");
    app.press("f1");
    assert!(!app.shows("keys-overview"));
}

#[gpui_kit::test]
fn ctrl_and_a_number_go_to_the_start_page_and_the_inbox_of_an_address(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _) = with_two(&world, cx);

    app.press("ctrl-1");
    assert!(app.shows("start-page") && !app.shows("inbox-page"));
    app.press("ctrl-2");
    assert!(app.shows("inbox-page"));
    app.press("down");
    assert!(app.shows("reader-mail"), "the keys are on the list");
}

#[gpui_kit::test]
fn an_empty_start_page_has_a_ring_only_for_the_keyboard(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    app.click("nav-start");
    assert!(!app.shows("start-ring"), "a click marks nothing");
    app.press("ctrl-1");
    assert!(app.shows("start-ring"), "the keys show where they are");
    app.click("nav-start");
    assert!(!app.shows("start-ring"));
}

#[gpui_kit::test]
fn f6_goes_from_the_list_to_the_mail_and_back(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, [_, newest]) = with_two(&world, cx);
    pick(&mut app, newest);

    app.press("f6");
    app.press("delete");
    assert_eq!(mails_left(&world), 2, "the list no longer has the keys");

    app.press("shift-f6");
    app.press("delete");
    assert_eq!(mails_left(&world), 1);
}

#[gpui_kit::test]
fn the_toolbar_is_reached_and_used_with_the_keyboard(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _) = with_two(&world, cx);
    app.press("ctrl-1");

    app.press("shift-f6");
    app.press("shift-f6");
    app.push_button();

    assert!(app.shows("composer"), "new mail is the first tool");
}

#[gpui_kit::test]
fn the_keys_stay_on_the_list_after_its_last_mail_is_gone(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _, folders) = setup(&world, cx);
    let filed = || {
        let mails = world.mail_store().folder_mails(folders.inbox);
        mails.unwrap().len()
    };
    app.press("ctrl-2");
    app.press("down");
    app.press("ctrl-a");

    app.press("delete");
    assert!(app.shows("inbox-empty"));
    app.press("ctrl-z");
    assert_eq!(filed(), 3);
    app.press("down");
    app.press("delete");

    assert_eq!(filed(), 2);
}

#[gpui_kit::test]
fn ctrl_z_takes_back_a_move_from_anywhere(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, [_, _, newest], folders) = setup(&world, cx);
    let filed = || {
        let mails = world.mail_store().folder_mails(folders.inbox);
        mails.unwrap().len()
    };
    pick(&mut app, newest);
    app.press("delete");
    assert_eq!(filed(), 2);

    app.press("f6");
    app.press("ctrl-z");

    assert_eq!(filed(), 3);
}

#[gpui_kit::test]
fn shift_f10_opens_the_menu_of_an_address(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _) = with_two(&world, cx);
    app.press("ctrl-1");
    app.press("shift-f6");

    app.press("shift-f10");
    app.press("down");
    app.press("enter");

    assert!(app.shows("account-save"));
}

#[gpui_kit::test]
fn the_links_of_a_mail_are_followed_without_a_mouse(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, [_, newest]) = with_two(&world, cx);
    pick(&mut app, newest);

    app.click("mail-links");
    app.press("down");
    app.press("enter");

    let opened = app.cx.opened_url();
    assert_eq!(opened.as_deref(), Some("https://example.org/bill"));
    assert_eq!(world.mail_store().drafts().unwrap().len(), 0);
}

#[gpui_kit::test]
fn ctrl_b_is_bold_while_writing_and_tab_leaves_the_text(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    app.press("ctrl-n");
    app.type_into("compose-subject", "Holiday");
    app.click("compose-text");
    let wide = app.width(("address", u64::try_from(AccountId(1).0).unwrap()));

    app.press("ctrl-b");
    app.cx.simulate_input("now");
    app.press("tab");
    app.cx.simulate_input("not in the text");
    app.press("ctrl-w");

    assert_eq!(
        app.width(("address", u64::try_from(AccountId(1).0).unwrap())),
        wide
    );
    let drafts = world.mail_store().drafts().unwrap();
    assert_eq!(drafts[0].draft.text, "**now**");
}
