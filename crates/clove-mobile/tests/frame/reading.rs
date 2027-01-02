//! Reading a mail: its table, links, pictures, files and the search in it.

use gpui_kit::{ScrollDelta, ScrollEvent, TestAppContext, point, px};

use crate::app::{App, mail};

/// The mail with the order, opened.
fn order(cx: &mut TestAppContext) -> App<'_> {
    let mut app = App::with_mails(cx);
    app.click("dock-inbox");
    // The chip of the first address, where the order is near the top.
    app.click(("chip", 1_usize));
    app.click(mail(7));
    app
}

#[gpui_kit::test]
fn a_wide_table_moves_in_its_own_box(cx: &mut TestAppContext) {
    let mut app = order(cx);

    let table = app.bounds(("mail-wide", 0_usize));
    let body = app.bounds("mail-body");
    let cell = app.bounds("mail-cell-0-0-4");

    assert!(table.size.width <= body.size.width);
    assert!(body.right() <= px(360.));
    assert!(
        cell.right() > table.right(),
        "the last column is off the page"
    );
}

#[gpui_kit::test]
fn the_menu_lists_the_links_and_warns_about_one_that_pretends(cx: &mut TestAppContext) {
    let mut app = order(cx);

    app.click("act-more");
    app.click("sheet-links");
    app.click(("link", 1_usize));

    assert!(app.shows("link-target"));
    assert!(app.shows("link-stay"));
    app.click("link-stay");
    assert!(!app.shows("link-target"));
    assert_eq!(app.cx.opened_url(), None);
}

#[gpui_kit::test]
fn a_link_is_opened_only_from_its_sheet(cx: &mut TestAppContext) {
    let mut app = order(cx);
    app.click("act-more");
    app.click("sheet-links");
    app.click(("link", 0_usize));
    assert_eq!(app.cx.opened_url(), None);

    app.click("link-open");

    let opened = app.cx.opened_url();
    assert_eq!(
        opened.as_deref(),
        Some("https://buchhandlung-keller.example/bestellung/20417")
    );
}

#[gpui_kit::test]
fn a_file_is_opened_and_saved(cx: &mut TestAppContext) {
    let mut app = order(cx);

    app.click(("open-file", 2_u64));
    app.click(("save-file", 2_u64));

    assert_eq!(
        *app.desk.done.borrow(),
        ["open Beleg.pdf", "save Beleg.pdf"]
    );
}

#[gpui_kit::test]
fn a_file_that_could_run_something_is_only_saved(cx: &mut TestAppContext) {
    let mut app = order(cx);

    app.click(("open-file", 3_u64));
    assert!(app.desk.done.borrow().is_empty());
    app.click("sheet-save");

    assert_eq!(*app.desk.done.borrow(), ["save ansicht.html"]);
}

#[gpui_kit::test]
fn the_search_in_a_mail_counts_its_matches_and_back_ends_it(cx: &mut TestAppContext) {
    let mut app = order(cx);
    app.click("act-more");
    app.click("sheet-find");

    app.cx.simulate_input("KE-");
    app.settle();

    assert_eq!(app.label("find-count").as_deref(), Some("1 von 2"));
    app.click("find-next");
    assert_eq!(app.label("find-count").as_deref(), Some("2 von 2"));
    app.back();
    app.back();
    assert!(!app.shows("phone-find"));
    assert!(app.shows(("reader", 7_usize)));
}

#[gpui_kit::test]
fn the_text_of_a_mail_can_be_shared(cx: &mut TestAppContext) {
    let mut app = order(cx);
    app.click("act-more");

    app.click("sheet-share");

    let done = app.desk.done.borrow();
    assert!(done[0].starts_with("share Guten Tag"));
}

#[gpui_kit::test]
fn blocked_pictures_are_fetched_only_after_a_tap(cx: &mut TestAppContext) {
    let mut app = order(cx);
    assert!(app.shows("load"));

    app.click("load");

    // The test servers have no pictures, so the line says that some are missing.
    assert!(!app.shows("load"));
    assert!(app.shows(("note-line", 0_usize)));
}

#[gpui_kit::test]
fn a_finger_on_a_wide_table_still_scrolls_the_page(cx: &mut TestAppContext) {
    let mut app = order(cx);
    let before = app.bounds(("mail-wide", 0_usize));

    app.cx.simulate_event(ScrollEvent {
        position: before.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-60.))),
        ..ScrollEvent::default()
    });
    app.settle();

    assert!(app.bounds(("mail-wide", 0_usize)).top() < before.top());
}
