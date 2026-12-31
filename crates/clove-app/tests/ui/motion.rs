//! What moves: a thing that leaves stays a moment without taking input, and with "Reduce
//! motion" it is gone at once.

use gpui_kit::{ElementId, TestAppContext, test::TestWindowExt as _};

use crate::{
    common::{App, World},
    reader,
    start::{important, line, started},
};

/// Clicks and draws one frame, without waiting for anything to end.
fn click_now(app: &mut App<'_>, id: impl Into<ElementId>) {
    app.cx.update(|window, cx| window.click(id, cx));
    app.cx.run_until_parked();
}

fn reduce_motion(app: &mut App<'_>) {
    app.press("ctrl-,");
    app.click("section-language");
    app.click("settings-motion");
    app.press("escape");
}

#[gpui_kit::test]
fn a_ticked_off_line_folds_away(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[important(1, 60), important(2, 120)]);

    click_now(&mut app, ("done", 1_u64));
    assert!(app.shows(line(1)), "it is still on its way out");
    app.settle();

    assert!(!app.shows(line(1)) && app.shows(line(2)));
}

#[gpui_kit::test]
fn a_closed_dialog_fades_and_takes_no_click(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[]);
    app.press("ctrl-,");

    click_now(&mut app, "modal-close");
    assert!(app.shows("settings-page"), "it is still fading");
    click_now(&mut app, "fold-sidebar");
    app.settle();

    assert!(world.saved_settings().sidebar_narrow);
    assert!(!app.shows("settings-page"));
}

#[gpui_kit::test]
fn the_side_panel_glides_to_its_new_width(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[]);
    let wide = app.width("sidebar");

    click_now(&mut app, "fold-sidebar");
    let on_the_way = app.width("sidebar");
    app.settle();

    assert!(on_the_way > app.width("sidebar") && on_the_way <= wide);
}

#[gpui_kit::test]
fn with_reduced_motion_nothing_waits_to_leave(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[important(1, 60), important(2, 120)]);
    reduce_motion(&mut app);

    click_now(&mut app, ("done", 1_u64));
    assert!(!app.shows(line(1)));
    app.press("ctrl-,");
    click_now(&mut app, "modal-close");

    assert!(!app.shows("settings-page"));
}

#[gpui_kit::test]
fn the_rows_of_a_list_come_in_from_below(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = reader::started(&world, cx);
    let key = reader::arrives(&world, 1, None);
    reader::open_inbox(&mut app, &world);
    let row = ("mail", u64::try_from(key.0).unwrap());
    let settled = app.top(row);
    app.click("nav-start");

    click_now(&mut app, "nav-inbox");
    let on_the_way = app.top(row);
    app.settle();

    assert!(on_the_way > settled);
    assert!((app.top(row) - settled).abs() < 0.1);
}
