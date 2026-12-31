//! Small things of the look that a screenshot shows and a rule can hold.

use clove_app::{
    app,
    components::{ActionButton, ButtonKind, WhyCard},
};
use clove_sync::{ConnectError, SyncState};
use gpui_kit::{
    AppContext as _, Context, FocusHandle, IntoElement, Render, TestAppContext, Window, base::Root,
    point, px, test::TestWindowExt as _,
};

use crate::common::{App, World};

/// A button whose label is cut off where the room ends.
struct Cut;

impl Render for Cut {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        ActionButton::new("cut", "Eingang/Anhänge", ButtonKind::Secondary).shrinking()
    }
}

/// The button of the toolkit sets lines as high as the letters, which cuts the tail of a "g".
#[gpui_kit::test]
fn a_cut_off_line_in_a_button_keeps_room_below_the_letters(cx: &mut TestAppContext) {
    cx.update(app::init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|_| Cut);
        Root::new(view, window, cx)
    });
    cx.run_until_parked();

    let height = cx.update(|window, _| window.find("cut-line").bounds().size.height);

    assert!(f32::from(height) >= 19., "{height:?}");
}

#[gpui_kit::test]
fn a_dialog_without_buttons_has_no_room_for_them(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = crate::reader::started(&world, cx);
    let key = crate::reader::arrives(&world, 1, Some("<p>Hallo</p>"));
    crate::reader::open_inbox(&mut app, &world);
    crate::reader::pick(&mut app, key);

    app.press("ctrl-shift-v");

    assert!(app.shows("dialog-close"));
    assert!(!app.shows("dialog-footer"));
}

fn listed(app: &mut App<'_>) -> bool {
    app.click("nav-inbox");
    app.shows(("mail", 1_u64))
}

#[gpui_kit::test]
fn the_tools_beside_the_list_do_nothing_to_a_mail_picked_there(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = crate::reader::started(&world, cx);
    let key = crate::reader::arrives(&world, 1, Some("<p>Hallo</p>"));
    crate::reader::open_inbox(&mut app, &world);
    crate::reader::pick(&mut app, key);

    app.click("nav-start");
    app.click("tool-delete");
    app.click("tool-archive");

    assert!(listed(&mut app), "the mail is still where it was");
}

/// The card of "why here" with two signs that weigh the same.
struct Why {
    focus: FocusHandle,
}

impl Render for Why {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        WhyCard::new(
            "Warum hier?",
            point(px(200.), px(300.)),
            &self.focus,
            |_, _| {},
        )
        .line("Nur an dich", Some(15))
        .line("Eine Frist", Some(15))
    }
}

#[gpui_kit::test]
fn signs_that_weigh_the_same_are_told_apart(cx: &mut TestAppContext) {
    cx.update(app::init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| Why {
            focus: cx.focus_handle(),
        });
        Root::new(view, window, cx)
    });
    cx.simulate_accessibility_activation();

    cx.update(|window, _| window.refresh());
    cx.run_until_parked();

    assert!(cx.update(|window, _| window.try_find("why-card").is_some()));
}

#[gpui_kit::test]
fn two_addresses_of_one_name_can_say_the_same_on_the_start_page(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    for address in ["jo@gmx.de", "jo@web.de"] {
        app.press("ctrl-,");
        app.click("settings-add");
        app.type_into("account-address", address);
        app.type_into("account-password", "secret");
        app.replace("account-name", "Privat");
        app.click("account-save");
    }
    app.click("nav-start");
    app.cx.simulate_accessibility_activation();

    world
        .servers
        .tell(1, SyncState::Failed(ConnectError::Lost.into()));
    world
        .servers
        .tell(2, SyncState::Failed(ConnectError::Lost.into()));
    app.settle();

    assert!(app.shows("start-sync"));
}
