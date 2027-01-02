//! The app at the size of the phone: taps, gestures, the way back and what is done with a
//! real mailbox, against servers that reach nowhere.
// A test that cannot set itself up fails by panicking, also outside the test functions.
#![allow(clippy::expect_used)]

#[path = "frame/app.rs"]
mod app;
#[path = "frame/reading.rs"]
mod reading;
#[path = "frame/setup.rs"]
mod setup;
mod support;

use std::time::Duration;

use clove_mobile::{nav::Page, saved::Store};
use gpui_kit::{Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext, TouchPhase, point, px};

use app::{App, mail};

fn inbox(cx: &mut TestAppContext) -> App<'_> {
    let mut app = App::with_mails(cx);
    app.click("dock-inbox");
    app
}

#[gpui_kit::test]
fn back_returns_from_a_mail_to_the_start(cx: &mut TestAppContext) {
    let mut app = inbox(cx);
    app.click(mail(3));
    assert_eq!(app.page(), Page::Reader(3));

    app.back();
    assert_eq!(app.page(), Page::Inbox(None));
    app.back();
    assert_eq!(app.page(), Page::Start);
}

#[gpui_kit::test]
fn opening_a_mail_marks_it_as_read(cx: &mut TestAppContext) {
    let mut app = inbox(cx);
    assert!(app.unread(3));

    app.click(mail(3));

    assert!(!app.unread(3));
    assert!(app.shows("glance"));
}

#[gpui_kit::test]
fn a_mail_without_its_text_is_fetched(cx: &mut TestAppContext) {
    let mut app = inbox(cx);

    app.click(mail(4));

    assert_eq!(app.text_of(4).as_deref(), Some("Fetched just now."));
}

#[gpui_kit::test]
fn the_side_panel_opens_and_back_closes_it(cx: &mut TestAppContext) {
    let mut app = inbox(cx);

    app.click("open-side");
    assert!(app.shows(("side-all", 0_usize)));
    app.back();

    assert!(!app.shows(("side-all", 0_usize)));
    assert_eq!(app.page(), Page::Inbox(None));
}

#[gpui_kit::test]
fn an_own_folder_lists_its_mails(cx: &mut TestAppContext) {
    let mut app = inbox(cx);
    app.click("open-side");
    app.click(("fold", 1_usize));
    let bills = app.folder("Rechnungen");

    app.click(("own", bills));

    assert!(app.shows(mail(13)));
    assert!(!app.shows(mail(1)));
}

#[gpui_kit::test]
fn a_finger_that_rests_on_a_mail_starts_picking(cx: &mut TestAppContext) {
    let mut app = inbox(cx);

    app.rest_on(mail(2));

    assert_eq!(app.picked(), [2]);
    assert_eq!(app.page(), Page::Inbox(None));
    app.click("pick-archive");
    assert!(app.shows("phone-toast"));
    assert!(app.shows(mail(2)));
}

fn swipe(app: &mut App<'_>, by: Point<Pixels>) {
    let position = app.middle(mail(2));
    for (delta, touch_phase) in [
        (point(px(0.), px(0.)), TouchPhase::Started),
        (by, TouchPhase::Moved),
        (point(px(0.), px(0.)), TouchPhase::Ended),
    ] {
        app.cx.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(delta),
            touch_phase,
            ..ScrollEvent::default()
        });
    }
    app.settle();
}

#[gpui_kit::test]
fn a_swipe_says_that_it_comes_later_and_keeps_the_mail(cx: &mut TestAppContext) {
    let mut app = inbox(cx);

    swipe(&mut app, point(px(150.), px(0.)));

    assert!(app.shows("phone-toast"));
    assert!(app.shows(mail(2)));
}

#[gpui_kit::test]
fn a_short_swipe_changes_nothing(cx: &mut TestAppContext) {
    let mut app = inbox(cx);

    swipe(&mut app, point(px(-40.), px(0.)));

    assert!(app.shows(mail(2)));
    assert!(!app.shows("phone-toast"));
}

#[gpui_kit::test]
fn pulling_the_list_down_fetches(cx: &mut TestAppContext) {
    let mut app = inbox(cx);
    let position = app.middle(mail(2));

    for (y, touch_phase) in [
        (0., TouchPhase::Started),
        (120., TouchPhase::Moved),
        (0., TouchPhase::Ended),
    ] {
        app.cx.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(y))),
            touch_phase,
            ..ScrollEvent::default()
        });
    }
    app.cx.run_until_parked();
    app.cx.update(|window, _| window.refresh());
    app.cx.run_until_parked();

    assert!(app.shows("fetching"));
    app.cx.executor().advance_clock(Duration::from_secs(2));
    app.settle();
    assert!(!app.shows("fetching"));
}

#[gpui_kit::test]
fn a_tap_on_the_dock_does_not_open_the_mail_below_it(cx: &mut TestAppContext) {
    let mut app = inbox(cx);

    app.click("dock-search");
    assert_eq!(app.page(), Page::Search);
    app.back();

    assert_eq!(app.page(), Page::Inbox(None));
}

#[gpui_kit::test]
fn a_sheet_closes_by_a_tap_beside_it(cx: &mut TestAppContext) {
    let mut app = inbox(cx);
    app.click("more");
    assert!(app.shows("sheet"));

    app.cx
        .simulate_click(point(px(20.), px(60.)), gpui_kit::Modifiers::none());
    app.settle();

    assert!(!app.shows("sheet"));
}

#[gpui_kit::test]
fn the_same_page_and_scheme_come_back_after_the_app_ended(cx: &mut TestAppContext) {
    let mut app = inbox(cx);
    app.click(mail(3));

    let saved = Store::in_folder(&app.folder_of_the_app()).load();

    assert_eq!(*saved.nav.page(), Page::Reader(3));
}
