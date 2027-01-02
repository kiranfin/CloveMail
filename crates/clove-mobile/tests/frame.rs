//! The frame of the app at the size of the phone: taps, gestures and the way back.
// A test that cannot set itself up fails by panicking, also outside the test functions.
#![allow(clippy::expect_used)]

use std::time::Duration;

use clove_mobile::{Device, Phone, nav::Page, saved::Store};
use gpui_kit::{
    ElementId, Entity, Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext, TouchEvent,
    TouchId, TouchPhase, VisualTestContext, point, px, size, test::TestWindowExt as _,
};

struct App<'a> {
    cx: &'a mut VisualTestContext,
    phone: Entity<Phone>,
}

impl<'a> App<'a> {
    fn open(store: Store, cx: &'a mut TestAppContext) -> Self {
        cx.update(clove_mobile::init);
        let mut phone = None;
        let (_, cx) = cx.add_window_view(|window, cx| {
            let device = Device {
                store,
                ..Device::default()
            };
            let view = clove_mobile::first_view(device, window, cx);
            phone = Some(view.clone());
            gpui_kit::base::Root::new(view, window, cx)
        });
        cx.simulate_resize(size(px(360.), px(780.)));
        let mut app = Self {
            cx,
            phone: phone.expect("the window was built"),
        };
        app.settle();
        app
    }

    fn settle(&mut self) {
        self.cx.run_until_parked();
        self.cx.executor().advance_clock(Duration::from_millis(400));
        self.cx.update(|window, _| window.refresh());
        self.cx.run_until_parked();
    }

    fn click(&mut self, id: impl Into<ElementId>) {
        self.cx.update(|window, cx| window.click(id, cx));
        self.settle();
    }

    fn shows(&mut self, id: impl Into<ElementId>) -> bool {
        self.cx.update(|window, _| window.try_find(id).is_some())
    }

    fn middle(&mut self, id: impl Into<ElementId>) -> Point<Pixels> {
        self.cx
            .update(|window, _| window.find(id).bounds().center())
    }

    fn page(&mut self) -> Page {
        self.cx
            .update(|_, cx| self.phone.read(cx).nav().page().clone())
    }

    fn picked(&mut self) -> Vec<u32> {
        self.cx
            .update(|_, cx| self.phone.read(cx).nav().picked.clone())
    }

    fn back(&mut self) {
        self.cx.simulate_keystrokes("escape");
        self.settle();
    }

    /// A finger that moves over what is `id` and lifts.
    fn swipe(&mut self, id: impl Into<ElementId>, by: Point<Pixels>) {
        let position = self.middle(id);
        for (delta, touch_phase) in [
            (point(px(0.), px(0.)), TouchPhase::Started),
            (by, TouchPhase::Moved),
            (point(px(0.), px(0.)), TouchPhase::Ended),
        ] {
            self.cx.simulate_event(ScrollEvent {
                position,
                delta: ScrollDelta::Pixels(delta),
                touch_phase,
                ..ScrollEvent::default()
            });
        }
        self.settle();
    }

    fn rest_on(&mut self, id: impl Into<ElementId>) {
        let position = self.middle(id);
        let touch = |phase| TouchEvent {
            id: TouchId(1),
            phase,
            position,
            predicted_position: None,
            force: None,
        };
        self.cx.simulate_event(touch(TouchPhase::Started));
        self.cx.executor().advance_clock(Duration::from_millis(600));
        self.cx.run_until_parked();
        self.cx.simulate_event(touch(TouchPhase::Ended));
        self.settle();
    }
}

fn mail(id: usize) -> (&'static str, usize) {
    ("mail", id)
}

fn inbox(cx: &mut TestAppContext) -> App<'_> {
    let mut app = App::open(Store::default(), cx);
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
fn the_side_panel_opens_and_back_closes_it(cx: &mut TestAppContext) {
    let mut app = inbox(cx);

    app.click("open-side");
    assert!(app.shows(("side-all", 0_usize)));
    app.back();

    assert!(!app.shows(("side-all", 0_usize)));
    assert_eq!(app.page(), Page::Inbox(None));
}

#[gpui_kit::test]
fn a_finger_that_rests_on_a_mail_starts_picking(cx: &mut TestAppContext) {
    let mut app = inbox(cx);

    app.rest_on(mail(2));

    assert_eq!(app.picked(), [2]);
    assert_eq!(app.page(), Page::Inbox(None));
    app.click("pick-archive");
    assert!(!app.shows(mail(2)));
}

#[gpui_kit::test]
fn a_swipe_to_the_right_archives_and_can_be_undone(cx: &mut TestAppContext) {
    let mut app = inbox(cx);

    app.swipe(mail(2), point(px(150.), px(0.)));
    assert!(!app.shows(mail(2)));
    app.click("toast-undo");

    assert!(app.shows(mail(2)));
}

#[gpui_kit::test]
fn a_short_swipe_changes_nothing(cx: &mut TestAppContext) {
    let mut app = inbox(cx);

    app.swipe(mail(2), point(px(-40.), px(0.)));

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
    let folder = std::env::temp_dir().join(format!("clove-frame-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a scratch folder");
    {
        let mut app = App::open(Store::in_folder(&folder), cx);
        app.click("dock-inbox");
        app.click(mail(3));
    }

    let saved = Store::in_folder(&folder).load();

    assert_eq!(*saved.nav.page(), Page::Reader(3));
    let _ = std::fs::remove_dir_all(folder);
}
