//! The page "Gestalten": every choice applies at once, goes back and can be kept.

use clove_app::theme::{self, Palette};
use clove_core::{
    Accent, AccentColor, Appearance, ColorScheme, Corners, IconStyle, Mood, Scene, Typeface,
};
use gpui_kit::TestAppContext;

use crate::common::{App, World};

fn open(app: &mut App<'_>) {
    app.click("design");
    assert!(app.shows("design-page"));
}

/// The look on screen, which has to be the saved one.
fn look(app: &mut App<'_>) -> Appearance {
    let shown = app.cx.update(|_, cx| theme::current(cx).appearance);
    assert_eq!(app.settings().appearance, shown);
    shown
}

#[gpui_kit::test]
fn a_mood_changes_everything_at_once_and_survives_a_restart(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    open(&mut app);

    app.click(("mood", 1_usize));

    let lakeside = Mood::Seeufer.appearance();
    assert_eq!(look(&mut app), lakeside);
    assert_eq!(world.saved_settings().appearance, lakeside);
    let mut next = world.start(cx);
    assert_eq!(look(&mut next), lakeside);
}

#[gpui_kit::test]
fn each_value_changes_the_app_at_once(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    open(&mut app);
    let mut expected = Appearance::default();

    app.click(("scheme-dot", 1_usize));
    expected.scheme = ColorScheme::Hell;
    assert_eq!(look(&mut app), expected);

    app.click(("accent-dot", 2_usize));
    expected.accent = Accent::Moos;
    assert_eq!(look(&mut app), expected);
    let painted = app.cx.update(|_, cx| theme::current(cx).colors.primary);
    assert_eq!(
        painted,
        Palette::load(expected.scheme, expected.accent).primary
    );

    app.click(("look-typeface", 2_usize));
    expected.typeface = Typeface::Buch;
    assert_eq!(look(&mut app), expected);

    app.click(("look-icons", 1_usize));
    expected.icons = IconStyle::Duo;
    assert_eq!(look(&mut app), expected);

    app.click(("look-corners", 2_usize));
    expected.corners = Corners::Rund;
    assert_eq!(look(&mut app), expected);

    app.click(("look-scene", 0_usize));
    expected.scene = Scene::Off;
    assert_eq!(look(&mut app), expected);
}

#[gpui_kit::test]
fn undo_takes_back_everything_since_the_page_was_opened(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_settings(r#"{"appearance":{"scheme":"Sand"}}"#);
    let mut app = world.start(cx);
    open(&mut app);
    let before = look(&mut app);

    app.click(("mood", 3_usize));
    app.click(("look-corners", 0_usize));
    app.click("design-back");

    assert_eq!(look(&mut app), before);
    assert_eq!(world.saved_settings().appearance, before);

    // Leaving the page and coming back makes what is on screen then the new start.
    app.click(("mood", 2_usize));
    app.click("nav-start");
    open(&mut app);
    app.click(("mood", 1_usize));
    app.click("design-back");
    assert_eq!(look(&mut app), Mood::Waldhuette.appearance());
}

#[gpui_kit::test]
fn a_mix_of_ones_own_can_be_saved_and_picked_again(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    open(&mut app);
    assert!(!app.shows(("mood", 6_usize)));

    app.click(("look-corners", 2_usize));
    app.click("design-save");

    let mine = look(&mut app);
    assert_eq!(world.saved_settings().own_mood, Some(mine));
    app.click(("mood", 0_usize));
    let mut next = world.start(cx);
    open(&mut next);
    next.click(("mood", 6_usize));
    assert_eq!(look(&mut next), mine);
}

#[gpui_kit::test]
fn a_color_of_ones_own_says_where_it_is_shown_otherwise(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    open(&mut app);
    assert!(!app.shows("accent-wheel"));

    app.click("accent-own");
    assert!(app.shows("accent-wheel"));
    app.replace("accent-code", "#000040");

    let dark = AccentColor::new(0, 0, 0x40);
    assert_eq!(look(&mut app).accent, Accent::Custom(dark));
    assert!(app.shows("accent-moved"), "too dark for outlines on black");

    app.click(("accent-dot", 0_usize));
    assert!(!app.shows("accent-wheel"));
    assert!(!app.shows("accent-moved"));
}
