//! The main window: what it starts with, its side panel, its look and its language.

use clove_app::theme::{self, Palette};
use clove_core::{Accent, ColorScheme, Mood, UiLanguage};
use gpui_kit::TestAppContext;

use crate::common::{App, World};

/// Widths of the side panel, with names and folded to icons.
const PANEL: f32 = 196.;
const RAIL: f32 = 42.;

fn background_of(app: &mut App<'_>) -> gpui_kit::Rgba {
    app.cx.update(|_, cx| theme::current(cx).colors.bg)
}

#[gpui_kit::test]
fn a_new_installation_shows_an_empty_start_page(cx: &mut TestAppContext) {
    let world = World::new();

    let mut app = world.start(cx);

    for part in [
        "sidebar",
        "start-page",
        "start-empty",
        "nav-start",
        "design",
    ] {
        assert!(app.shows(part), "{part}");
    }
    assert!(!app.shows("trouble"));
    assert_eq!(world.settings_file(), "", "looking writes nothing");
}

#[gpui_kit::test]
fn the_side_panel_folds_by_button_and_key_and_stays_so(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    app.click("fold-sidebar");
    assert_eq!(app.width("sidebar"), RAIL);
    assert!(world.saved_settings().sidebar_narrow);

    app.press("ctrl-b");
    assert_eq!(app.width("sidebar"), PANEL);
    app.press("ctrl-b");

    let mut next = world.start(cx);
    assert_eq!(next.width("sidebar"), RAIL, "the next start keeps it");
}

#[gpui_kit::test]
fn a_mood_from_the_menu_is_applied_and_survives_a_restart(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    app.click("design");
    // To the submenu of the moods, into it and to the second one. The menu sits at the right
    // edge of the window, so its submenu opens to the left.
    app.press("down");
    app.press("left");
    app.press("down");
    app.press("enter");

    let lakeside = Mood::Seeufer.appearance();
    assert_eq!(app.settings().appearance, lakeside);
    assert_eq!(world.saved_settings().appearance, lakeside);

    let mut next = world.start(cx);
    let expected = Palette::load(ColorScheme::Nebel, Accent::Petrol).bg;
    assert_eq!(background_of(&mut next), expected);
}

#[gpui_kit::test]
fn a_saved_scheme_colors_the_window(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_settings(r#"{"appearance":{"scheme":"Hell"}}"#);

    let mut app = world.start(cx);

    let light = Palette::load(ColorScheme::Hell, Accent::Blau).bg;
    assert_eq!(background_of(&mut app), light);
}

#[gpui_kit::test]
fn windows_decides_the_language_unless_the_settings_do(cx: &mut TestAppContext) {
    let mut world = World::new();
    world.windows_speaks = UiLanguage::English;

    let mut app = world.start(cx);
    assert_eq!(app.label("fold-sidebar"), "Fold side panel");

    world.seed_settings(r#"{"language":"German"}"#);
    let mut next = world.start(cx);
    assert_eq!(next.label("fold-sidebar"), "Seitenleiste einklappen");
}

#[gpui_kit::test]
fn damaged_settings_are_said_and_left_as_they_are(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_settings("{");

    let mut app = world.start(cx);
    assert!(app.shows("trouble"));

    app.press("ctrl-b");
    assert_eq!(app.width("sidebar"), RAIL, "the choice holds for this run");
    assert_eq!(world.settings_file(), "{");
}

#[gpui_kit::test]
fn closing_the_window_remembers_its_place(cx: &mut TestAppContext) {
    let world = World::new();
    let app = world.start(cx);

    assert!(app.cx.simulate_close());

    assert!(world.saved_settings().window.is_some());
}
