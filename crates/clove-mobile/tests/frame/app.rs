//! The app in a test window, and what a finger does with it.

use std::{path::PathBuf, rc::Rc, sync::Arc, time::Duration};

use clove_core::mail::{FolderId, MessageKey};
use clove_mobile::{Device, Phone, nav::Page, saved::Store};
use clove_store::MailStore;
use gpui_kit::{
    Bounds, ElementId, Entity, Pixels, Point, TestAppContext, TouchEvent, TouchId, TouchPhase,
    VisualTestContext, px, size, test::TestWindowExt as _,
};
use jiff::Timestamp;

use crate::support::{Fake, Scratch, Table, seed};

pub struct App<'a> {
    pub cx: &'a mut VisualTestContext,
    pub phone: Entity<Phone>,
    pub servers: Arc<Fake>,
    pub desk: Rc<Table>,
    scratch: Scratch,
}

impl<'a> App<'a> {
    /// The app with the invented mailbox.
    pub fn with_mails(cx: &'a mut TestAppContext) -> Self {
        let scratch = Scratch::new();
        seed(&scratch.database(), Timestamp::now().as_second());
        Self::open(scratch, cx)
    }

    /// The app before the first address.
    pub fn empty(cx: &'a mut TestAppContext) -> Self {
        Self::open(Scratch::new(), cx)
    }

    fn open(scratch: Scratch, cx: &'a mut TestAppContext) -> Self {
        cx.update(clove_mobile::init);
        let servers = Fake::new(scratch.database());
        let desk = Rc::new(Table::default());
        let device = Device {
            store: Store::in_folder(&scratch.0),
            database: scratch.database(),
            servers: servers.clone(),
            desk: desk.clone(),
            text_scale: 1.0,
            bars: (px(0.), px(0.)),
            on_look: |_| {},
        };
        let mut phone = None;
        let (_, cx) = cx.add_window_view(|window, cx| {
            let view = clove_mobile::first_view(device, window, cx);
            phone = Some(view.clone());
            gpui_kit::base::Root::new(view, window, cx)
        });
        cx.simulate_resize(size(px(360.), px(780.)));
        let mut app = Self {
            cx,
            phone: phone.expect("the window was built"),
            servers,
            desk,
            scratch,
        };
        app.settle();
        app
    }

    pub fn folder_of_the_app(&self) -> PathBuf {
        self.scratch.0.clone()
    }

    pub fn store(&self) -> MailStore {
        MailStore::open(&self.scratch.database()).expect("the database")
    }

    pub fn settle(&mut self) {
        // A second round for what waits out the pause between two reads.
        for _ in 0..2 {
            self.cx.run_until_parked();
            self.cx.executor().advance_clock(Duration::from_millis(600));
            self.cx.update(|window, _| window.refresh());
            self.cx.run_until_parked();
        }
    }

    pub fn click(&mut self, id: impl Into<ElementId>) {
        self.cx.update(|window, cx| window.click(id, cx));
        self.settle();
    }

    /// Clicks into a field and types.
    pub fn type_into(&mut self, id: &'static str, text: &str) {
        self.click(id);
        self.cx.simulate_input(text);
        self.settle();
    }

    pub fn shows(&mut self, id: impl Into<ElementId>) -> bool {
        self.cx.update(|window, _| window.try_find(id).is_some())
    }

    pub fn middle(&mut self, id: impl Into<ElementId>) -> Point<Pixels> {
        self.cx
            .update(|window, _| window.find(id).bounds().center())
    }

    pub fn bounds(&mut self, id: impl Into<ElementId>) -> Bounds<Pixels> {
        self.cx.update(|window, _| window.find(id).bounds())
    }

    pub fn label(&mut self, id: impl Into<ElementId>) -> Option<String> {
        self.cx
            .update(|window, _| window.find(id).label().map(str::to_owned))
    }

    pub fn page(&mut self) -> Page {
        self.cx
            .update(|_, cx| self.phone.read(cx).nav().page().clone())
    }

    pub fn picked(&mut self) -> Vec<i64> {
        self.cx
            .update(|_, cx| self.phone.read(cx).nav().picked.clone())
    }

    pub fn back(&mut self) {
        self.cx.simulate_keystrokes("escape");
        self.settle();
    }

    pub fn unread(&self, key: i64) -> bool {
        let mail = self.store().message(MessageKey(key)).expect("read");
        !mail.expect("the mail").flags.seen
    }

    pub fn text_of(&self, key: i64) -> Option<String> {
        let body = self.store().body(MessageKey(key)).expect("read");
        body.and_then(|body| body.text)
    }

    /// The number of the folder `name` of the first address, as part of an id.
    pub fn folder(&self, name: &str) -> usize {
        let store = self.store();
        let first = store.accounts().expect("read")[0].id;
        let folders = store.folders(first).expect("read");
        let found = folders.iter().find(|folder| folder.name == name);
        let FolderId(id) = found.expect("the folder").id;
        usize::try_from(id).expect("a positive number")
    }

    pub fn rest_on(&mut self, id: impl Into<ElementId>) {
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

pub fn mail(key: usize) -> (&'static str, usize) {
    ("mail", key)
}
