//! What the user arranges in the side panel: what stays open, which folders show, the
//! favorites and the order of the addresses.

use clove_core::mail::{AccountId, FolderRole};
use gpui_kit::{ElementId, Modifiers, MouseButton, TestAppContext};

use crate::{
    common::{App, World},
    folders::{ADDRESS, add, arrow, folders, mail, put},
};

const USUAL: [(&str, Option<FolderRole>); 4] = [
    ("INBOX", Some(FolderRole::Inbox)),
    ("Reisen", None),
    ("Reisen/Italien", None),
    ("Sent", Some(FolderRole::Sent)),
];

/// Picks the entry `at` of the menu of the right button, counted from one.
pub fn choose(app: &mut App<'_>, on: impl Into<ElementId>, at: usize) {
    let on = on.into();
    let middle = app.cx.update(|window, _| {
        use gpui_kit::test::TestWindowExt as _;
        window.find(on).bounds().center()
    });
    app.cx
        .simulate_mouse_down(middle, MouseButton::Right, Modifiers::none());
    app.settle();
    for _ in 0..at {
        app.press("down");
    }
    app.press("enter");
}

/// An address with its folders, opened. Returns their ids in the order of `USUAL`.
fn opened(app: &mut App<'_>, world: &World) -> Vec<u64> {
    add(app);
    let ids = folders(app, world, &USUAL);
    app.click(arrow(ADDRESS));
    ids
}

/// The entries of the menu of a folder of one's own.
const FAVORITE_OWN: usize = 4;
const HIDE_OWN: usize = 5;
/// "Manage folders" in the menu of an address.
const MANAGE: usize = 3;

fn add_second(app: &mut App<'_>) {
    app.click("add-address");
    app.type_into("account-address", "max@web.de");
    app.type_into("account-password", "secret");
    app.click("account-save");
}

fn names(app: &mut App<'_>) -> Vec<String> {
    let accounts = app.accounts().into_iter();
    accounts
        .map(|account| account.settings.address.as_str().to_owned())
        .collect()
}

#[gpui_kit::test]
fn what_was_open_is_open_after_a_restart(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    let ids = opened(&mut app, &world);
    app.click(arrow(("folder", ids[1])));

    let mut next = world.start(cx);

    assert!(next.shows(("folder", ids[1])) && next.shows(("folder", ids[2])));
    next.click(arrow(ADDRESS));
    let mut last = world.start(cx);
    assert!(!last.shows(("folder", ids[1])));
}

#[gpui_kit::test]
fn a_folder_hidden_by_its_menu_comes_back_in_the_dialog(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    let ids = opened(&mut app, &world);
    let travel = ("folder", ids[1]);

    choose(&mut app, travel, HIDE_OWN);
    assert!(!app.shows(travel) && app.shows(("folder", ids[3])));

    choose(&mut app, ADDRESS, MANAGE);
    app.click(("folder-shown", ids[1]));
    app.click("account-cancel");
    assert!(!app.shows(travel), "cancel drops what was checked");

    choose(&mut app, ADDRESS, MANAGE);
    app.click(("folder-shown", ids[1]));
    app.click("account-save");
    assert!(app.shows(travel));
}

#[gpui_kit::test]
fn a_favorite_stands_at_the_top_counts_and_goes_again(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    let ids = opened(&mut app, &world);
    put(&mut app, &world, ids[1], &[mail(1, "Verona")]);
    let (travel, favorite) = (("folder", ids[1]), ("favorite", ids[1]));

    choose(&mut app, travel, FAVORITE_OWN);

    assert!(app.shows(travel), "it stays in the tree");
    assert!(app.top(favorite) < app.top(ADDRESS));
    assert_eq!(app.label(favorite), "Reisen, 1");
    app.click(arrow(ADDRESS));
    app.click(favorite);
    assert!(app.shows(("mail", 1_u64)) && !app.shows(travel));

    choose(&mut app, favorite, FAVORITE_OWN);
    assert!(!app.shows(favorite));
}

#[gpui_kit::test]
fn addresses_move_by_menu_and_by_keys(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app);
    add_second(&mut app);
    let second = ("address", 2_u64);
    // A mail that only the second address has.
    let mut store = world.mail_store();
    let inbox = store.folder(AccountId(2), FolderRole::Inbox, "INBOX");
    let inbox = u64::try_from(inbox.unwrap().id.0).unwrap();
    put(&mut app, &world, inbox, &[mail(1, "Hallo")]);

    // "Edit", "rules", "manage folders", "up"; "down" is off at the end.
    choose(&mut app, second, 4);
    assert_eq!(names(&mut app), ["max@web.de", "jo@gmx.de"]);
    assert!(app.top(second) < app.top(ADDRESS));
    app.press("ctrl-2");
    assert!(
        app.shows(("mail", 1_u64)),
        "the second address is the first now"
    );

    app.click(second);
    app.press("ctrl-shift-down");
    assert_eq!(names(&mut app), ["jo@gmx.de", "max@web.de"]);
}

/// Drags the entry `from` and lets it go on `to`.
fn drag(app: &mut App<'_>, from: impl Into<ElementId>, to: impl Into<ElementId>) {
    let (from, to) = (from.into(), to.into());
    let (from, to) = app.cx.update(|window, _| {
        use gpui_kit::test::TestWindowExt as _;
        let middle = |id| window.find(id).bounds().center();
        (middle(from), middle(to))
    });
    let left = MouseButton::Left;
    app.cx.simulate_mouse_down(from, left, Modifiers::none());
    app.cx.simulate_mouse_move(to, left, Modifiers::none());
    app.settle();
    app.cx.simulate_mouse_up(to, left, Modifiers::none());
    app.settle();
}

#[gpui_kit::test]
fn folders_of_ones_own_move_by_menu_keys_and_dragging(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app);
    let own = [
        ("INBOX", Some(FolderRole::Inbox)),
        ("Alt", None),
        ("Reisen", None),
        ("Verein", None),
    ];
    let ids = folders(&mut app, &world, &own);
    app.click(arrow(ADDRESS));
    let [old, travel, club] = [1, 2, 3].map(|at| ("folder", ids[at]));

    // Below "new subfolder", "rename", "use as", "favorite" and "hide": "up".
    choose(&mut app, club, 6);
    assert!(app.top(old) < app.top(club) && app.top(club) < app.top(travel));

    app.click(club);
    app.press("ctrl-shift-up");
    assert!(app.top(club) < app.top(old));

    drag(&mut app, club, travel);
    assert!(
        app.top(travel) < app.top(club),
        "it takes the place of that one"
    );

    let mut next = world.start(cx);
    assert!(next.top(old) < next.top(travel) && next.top(travel) < next.top(club));
}

#[gpui_kit::test]
fn every_folder_moves_in_the_side_panel_and_on_the_tab(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    let ids = opened(&mut app, &world);
    // `ids`: inbox, Reisen, Reisen/Italien, Sent.
    let [inbox, travel, sent] = [0, 1, 3].map(|at| ("folder", ids[at]));

    app.click(sent);
    app.press("ctrl-shift-up");
    assert!(app.top(sent) < app.top(inbox));

    choose(&mut app, ADDRESS, MANAGE);
    let [inbox_line, travel_line, sent_line] = [0, 1, 3].map(|at| ("folder-line", ids[at]));
    drag(&mut app, travel_line, sent_line);
    assert!(
        app.top(travel_line) < app.top(sent_line),
        "the tab reads anew"
    );
    assert!(app.top(travel) < app.top(sent), "and so does the panel");

    app.click(("folder-down", ids[1]));
    assert!(app.top(sent_line) < app.top(travel_line));
    app.click(("folder-up", ids[1]));
    assert!(app.top(travel_line) < app.top(sent_line));

    // "New subfolder", "rename", then "down"; "up" is off at the top.
    choose(&mut app, travel_line, 3);
    assert!(app.top(sent_line) < app.top(travel_line));
    assert!(app.top(travel_line) < app.top(inbox_line));
}
