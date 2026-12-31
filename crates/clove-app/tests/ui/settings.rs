//! The page of settings: every section, what it changes and the way there with the keys.

use clove_core::{LanguageChoice, Motion, UndoWindow, importance::Choice};
use gpui_kit::{TestAppContext, test::TestWindowExt as _};

use crate::{
    common::{App, World},
    reader::started,
};

fn open(app: &mut App<'_>, section: &'static str) {
    app.press("ctrl-,");
    app.click(section);
}

/// Presses and releases: a button acts when the key comes up again.
fn key(app: &mut App<'_>, key: &str) {
    app.cx.update(|window, cx| window.press(key, cx));
    app.settle();
}

#[gpui_kit::test]
fn the_keys_open_the_page_also_without_an_address(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    assert!(!app.shows("settings-page"));

    app.press("ctrl-,");

    assert!(app.shows("settings-page") && app.shows("settings-add"));
    app.click("settings-add");
    assert!(app.shows("dialog-close"));
}

#[gpui_kit::test]
fn an_address_is_edited_and_its_rules_are_opened_from_here(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);

    open(&mut app, "section-addresses");
    app.click(("settings-edit", 1_u64));
    assert!(app.shows("account-remove"));
    app.click("dialog-close");
    assert!(app.shows("settings-page"));

    app.click("section-rules");
    app.click(("settings-rules", 1_u64));
    assert!(app.shows("rules-page"));
}

#[gpui_kit::test]
fn writing_language_and_motion_change_at_once_and_are_saved(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    open(&mut app, "section-writing");
    app.click(("settings-undo", 1_usize));
    assert_eq!(world.saved_settings().undo, UndoWindow::Five);

    app.click("section-language");
    app.click("settings-motion");
    assert_eq!(world.saved_settings().motion, Motion::Reduced);
    app.click(("settings-language", 2_usize));
    assert_eq!(world.saved_settings().language, LanguageChoice::English);
    assert!(app.label("section-writing").starts_with("Writing"));
}

#[gpui_kit::test]
fn what_was_said_about_a_sender_is_listed_and_taken_back(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    open(&mut app, "section-start");
    assert!(app.shows("no-senders"));

    world
        .mail_store()
        .set_sender("max@example.org", Some(Choice::Never))
        .unwrap();
    app.click("section-start");
    app.click(("forget-sender", 0_usize));

    assert!(app.shows("no-senders"));
    let said = world.mail_store().sender_choice("max@example.org");
    assert_eq!(said.unwrap(), None);
}

#[gpui_kit::test]
fn tab_and_enter_reach_the_sections_and_their_controls(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    app.press("ctrl-,");

    // The third entry of the list of sections.
    app.press("tab");
    app.press("tab");
    app.press("tab");
    key(&mut app, "enter");
    assert!(app.shows(("settings-undo", 0_usize)));

    // Past the seven sections below it to the first choice.
    for _ in 0..8 {
        app.press("tab");
    }
    key(&mut app, "enter");
    assert_eq!(world.saved_settings().undo, UndoWindow::Off);
}

fn add(app: &mut App<'_>, address: &str) {
    app.press("ctrl-,");
    app.click("settings-add");
    app.type_into("account-address", address);
    app.type_into("account-password", "secret");
    app.click("account-save");
}

#[gpui_kit::test]
fn notifications_open_with_two_addresses_that_say_the_same(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");
    add(&mut app, "jo@web.de");
    // Only a tree for screen readers, as Windows asks for one, holds each id to one node.
    app.cx.simulate_accessibility_activation();

    open(&mut app, "section-notify");

    assert!(app.shows(("notify-address", 1_u64)));
    assert!(app.shows(("notify-address", 2_u64)));
}

#[gpui_kit::test]
fn senders_marked_alike_are_listed_together(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    let mut store = world.mail_store();
    for sender in ["max@example.org", "eva@example.org"] {
        store.set_sender(sender, Some(Choice::Never)).unwrap();
    }

    app.cx.simulate_accessibility_activation();
    open(&mut app, "section-start");

    assert!(app.shows(("forget-sender", 0_usize)));
    assert!(app.shows(("forget-sender", 1_usize)));
}

#[gpui_kit::test]
fn the_about_section_names_the_version_the_licenses_and_what_changed(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    open(&mut app, "section-about");

    assert!(app.shows(("about-changes", 0_usize)));
    app.click("about-licenses");
    let opened = app.cx.cx.opened_url();
    assert_eq!(
        opened.as_deref(),
        Some("https://github.com/kiranfin/CloveMail/blob/main/THIRD-PARTY-LICENSES.txt")
    );
}
