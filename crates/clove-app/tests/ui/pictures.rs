//! Pictures from the web without a click, for the one who turned that on.

use clove_core::Settings;
use gpui_kit::TestAppContext;

use crate::{
    common::{App, World},
    reader::{arrives, open_inbox, pick, started},
};

const WITH_PICTURE: &str = "<p>Hallo</p><img src=\"https://example.org/a.png\" width=\"200\">";

fn asked(world: &World) -> usize {
    world.servers.pictures_asked.lock().unwrap().len()
}

fn turn_on_in_the_settings(app: &mut App<'_>) {
    app.press("ctrl-,");
    app.click("section-reading");
    app.click("settings-pictures");
    app.press("escape");
}

#[gpui_kit::test]
fn with_the_switch_on_pictures_load_as_the_mail_opens(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_settings(r#"{"load_pictures":true}"#);
    let mut app = started(&world, cx);
    let key = arrives(&world, 1, Some(WITH_PICTURE));
    open_inbox(&mut app, &world);

    pick(&mut app, key);

    assert_eq!(asked(&world), 1);
    assert!(!app.shows("pictures-line"));
}

#[gpui_kit::test]
fn turning_the_switch_on_loads_the_open_mail_and_is_kept(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    let key = arrives(&world, 1, Some(WITH_PICTURE));
    open_inbox(&mut app, &world);
    pick(&mut app, key);
    assert_eq!(asked(&world), 0);

    turn_on_in_the_settings(&mut app);

    let Settings { load_pictures, .. } = world.saved_settings();
    assert!(load_pictures);
    assert_eq!(asked(&world), 1);
}

/// What a screen reader hears of the window.
fn heard(app: &mut App<'_>) -> String {
    app.cx.simulate_accessibility_activation();
    app.cx.update(|window, _| window.refresh());
    app.settle();
    let tree = app.cx.update(|window, _| window.debug_a11y_tree_json());
    tree.unwrap()
}

#[gpui_kit::test]
fn a_loaded_picture_is_drawn_in_place_of_its_box(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    let html = "<p>Hallo</p><img src=\"https://example.org/a.png\" alt=\"Angebot\" width=\"200\">";
    let key = arrives(&world, 1, Some(html));
    open_inbox(&mut app, &world);
    pick(&mut app, key);
    // A box says that its picture is blocked, a drawn picture only its own words.
    assert!(heard(&mut app).contains("\"Bild blockiert: Angebot\""));

    app.click("load-pictures");

    let after = heard(&mut app);
    assert!(after.contains("\"Angebot\"") && !after.contains("Bild blockiert"));
}
