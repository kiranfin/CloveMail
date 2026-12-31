//! Newer versions: what is offered at the start and in the settings, loading and checking the
//! installer, and closing for Setup without losing anything.

use std::sync::atomic::Ordering;

use clove_core::compose::State;
use gpui_kit::TestAppContext;

use crate::{
    common::{App, World},
    send::{closed, last_click, state, waiting},
};

/// A world in which version 9.0.0 is out.
fn newer() -> World {
    let world = World::new();
    world.releases.publish("9.0.0");
    world
}

fn section(app: &mut App<'_>) {
    app.press("ctrl-,");
    app.click("section-updates");
}

fn pending(world: &World) -> Option<std::path::PathBuf> {
    world.releases.pending.lock().unwrap().clone()
}

#[gpui_kit::test]
fn a_newer_version_is_offered_at_the_start_and_can_wait(cx: &mut TestAppContext) {
    let world = newer();
    let mut app = world.start(cx);
    assert!(app.shows("update-now") && app.shows("update-skip"));
    // The marks of the notes are gone, and nothing turns the writing around.
    assert!(app.tree().contains("Something new\u{fffd}"));

    // Keys do not act behind the dialog.
    app.press("ctrl-,");
    assert!(!app.shows("settings-page"));
    app.click("update-later");

    assert!(!app.shows("update-now"));
    assert_eq!(app.settings().skipped_update, None);
    section(&mut app);
    app.click("show-update");
    assert!(app.shows("update-now") && !app.shows("settings-page"));
    app.press("escape");
    assert!(!app.shows("update-now"));
}

#[gpui_kit::test]
fn a_skipped_version_is_only_offered_when_asked_for(cx: &mut TestAppContext) {
    let world = newer();
    let mut app = world.start(cx);
    app.click("update-skip");
    assert_eq!(
        world.saved_settings().skipped_update.as_deref(),
        Some("9.0.0")
    );

    let mut app = world.start(cx);
    assert!(!app.shows("update-now"));
    section(&mut app);
    app.click("check-now");

    assert!(app.shows("show-update") && !app.shows("update-now"));
}

#[gpui_kit::test]
fn the_search_at_the_start_can_be_switched_off(cx: &mut TestAppContext) {
    let world = newer();
    world.seed_settings(r#"{"no_update_check":true}"#);
    let mut app = world.start(cx);
    assert!(!app.shows("update-now"));
    assert_eq!(world.releases.asked.load(Ordering::Relaxed), 0);

    section(&mut app);
    app.click("settings-update-check");

    assert!(!world.saved_settings().no_update_check);
}

#[gpui_kit::test]
fn without_a_connection_only_a_search_by_hand_says_so(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    assert!(!app.shows("update-now") && !app.shows("dialog-close"));
    section(&mut app);
    assert!(!app.shows("update-answer"));

    app.click("check-now");
    assert!(
        app.tree()
            .contains("Nach Updates konnte nicht gesucht werden")
    );

    world.releases.publish(env!("CARGO_PKG_VERSION"));
    app.click("check-now");
    assert!(app.tree().contains("ist auf dem neuesten Stand"));
    assert!(!app.shows("show-update"));
}

#[gpui_kit::test]
fn the_checked_installer_waits_for_the_app_to_close(cx: &mut TestAppContext) {
    let world = newer();
    let mut app = world.start(cx);

    last_click(&mut app, "update-now");

    assert!(closed(&mut app));
    let setup = pending(&world).unwrap();
    assert!(setup.ends_with("CloveMail-9.0.0-setup.exe"));
    assert_eq!(std::fs::read(setup).unwrap(), b"made up installer");
}

#[gpui_kit::test]
fn a_changed_installer_is_not_started(cx: &mut TestAppContext) {
    let world = newer();
    world.releases.changed.store(true, Ordering::Relaxed);
    let mut app = world.start(cx);

    app.click("update-now");

    assert!(app.shows("update-retry") && app.shows("update-page"));
    assert!(app.tree().contains("wurde nicht gestartet"));
    assert_eq!(pending(&world), None);
    world.releases.changed.store(false, Ordering::Relaxed);
    last_click(&mut app, "update-retry");
    assert!(closed(&mut app));
}

#[gpui_kit::test]
fn the_portable_program_leads_to_the_release_page(cx: &mut TestAppContext) {
    let world = newer();
    world.releases.portable.store(true, Ordering::Relaxed);
    let mut app = world.start(cx);

    app.click("update-now");

    let page = "https://github.com/kiranfin/CloveMail/releases/tag/v9.0.0";
    assert_eq!(app.cx.cx.opened_url().as_deref(), Some(page));
    assert!(!app.shows("update-now"));
    assert_eq!(pending(&world), None);
}

#[gpui_kit::test]
fn an_update_asks_about_a_waiting_mail_first(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_settings(r#"{"no_update_check":true}"#);
    let mut app = waiting(&world, cx);
    world.releases.publish("9.0.0");
    section(&mut app);
    app.click("check-now");
    app.click("show-update");

    app.click("update-now");

    assert!(app.shows("quit-keep"));
    app.click("dialog-close");
    // Staying drops the installer, the version is still offered.
    assert!(!app.shows("quit-keep") && !app.shows("update-now"));
    assert_eq!(pending(&world), None);
    assert!(matches!(state(&world), Some(State::Waiting { .. })));

    section(&mut app);
    app.click("show-update");
    app.click("update-now");
    last_click(&mut app, "quit-keep");
    assert!(closed(&mut app));
    assert_eq!(state(&world), Some(State::Draft));
    assert!(pending(&world).is_some());
}
