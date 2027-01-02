//! The one view of the app: the frame around the pages, and what a tap changes.

mod dock;
mod folders;
mod frame;
mod list;
mod mails;
mod opened;
mod reader;
mod reader_files;
mod reader_find;
mod reader_head;
mod reader_links;
mod reader_sheets;
mod rows;
mod search;
mod setup;
mod sheets;
mod shelf;
mod side;
mod start;

use std::{path::PathBuf, rc::Rc, sync::Arc, time::Duration};

use clove_core::{Appearance, ColorScheme};
use clove_flow::{accounts::AccountBook, servers::Servers};
use clove_ui::{
    components::{FieldEvent, FieldState, field_state, phone::Tap},
    strings, theme,
};
use gpui_kit::{
    Context, Entity, FocusHandle, ListAlignment, ListState, Pixels, SharedString, Subscription,
    Window, px,
};

use crate::{
    desk::Desk,
    nav::{Back, Nav, Page},
    saved::{Saved, Store},
};

/// What the phone says about itself, and what the app works with.
pub struct Device {
    /// Where the app keeps what it remembers.
    pub store: Store,
    /// The file of the mail database.
    pub database: PathBuf,
    /// The mail servers and the passwords.
    pub servers: Arc<dyn Servers>,
    /// The other apps of the phone.
    pub desk: Rc<dyn Desk>,
    /// How much larger than usual Android wants text.
    pub text_scale: f32,
    /// Room for bars of the system that the window does not report, for screenshots.
    pub bars: (Pixels, Pixels),
    /// Told whether the scheme is a light one, so that the icons of the system stay seen.
    pub on_look: fn(light: bool),
}

/// The app on the phone.
pub struct Phone {
    device: Device,
    nav: Nav,
    scheme: ColorScheme,
    book: AccountBook,
    shelf: shelf::Shelf,
    reading: shelf::Reading,
    /// The mail that is being read.
    opened: Option<opened::Opened>,
    /// How often a sentence was jumped to.
    jumps: u64,
    find_field: Entity<FieldState>,
    setup: setup::Setup,
    /// A short note above the dock, with which one it is, so that an old timer does not take
    /// a new one away.
    note: Option<(SharedString, u64)>,
    notes: u64,
    fetching: bool,
    list: ListState,
    rows: Vec<rows::Row>,
    field: Entity<FieldState>,
    focus: FocusHandle,
    _typed: [Subscription; 2],
}

const NOTE_STAYS: Duration = Duration::from_secs(5);

impl Phone {
    /// The app as `device` left it.
    pub fn new(device: Device, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let Saved { nav, scheme } = device.store.load();
        apply(scheme, device.on_look, cx);
        let field = field_state(strings::SEARCH, false, window, cx);
        field.update(cx, |field, cx| {
            field.set_value(nav.query.clone(), window, cx);
        });
        let typed = cx.subscribe(&field, |this, field, event: &FieldEvent, cx| {
            if matches!(event, FieldEvent::Change) {
                this.nav.query = field.read(cx).value().to_string();
                this.restart(cx);
                this.changed(cx);
            }
        });
        let find_field = field_state(strings::FIND_IN_MAIL, false, window, cx);
        let sought = cx.subscribe(&find_field, |this, _, event: &FieldEvent, cx| {
            if matches!(event, FieldEvent::Change) {
                this.step_to(0, cx);
            }
        });
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        clove_flow::opened_files::forget_opened(&device.database);
        let mut book = AccountBook::open(&device.database, Arc::clone(&device.servers));
        book.watch_all();
        let mut this = Self {
            setup: setup::Setup::new(window, cx),
            device,
            nav,
            scheme,
            book,
            shelf: shelf::Shelf::default(),
            reading: shelf::Reading::default(),
            opened: None,
            jumps: 0,
            find_field,
            note: None,
            notes: 0,
            fetching: false,
            list: ListState::new(0, ListAlignment::Top, px(400.)),
            rows: Vec::new(),
            field,
            focus,
            _typed: [typed, sought],
        };
        this.listen(cx);
        this.restart(cx);
        if let Page::Reader(id) = *this.nav.page() {
            this.open_mail(id, cx);
        }
        this
    }

    /// Where the user is.
    #[must_use]
    pub fn nav(&self) -> &Nav {
        &self.nav
    }

    /// Takes in the news of the fetching, and reads again what they changed.
    fn listen(&mut self, cx: &mut Context<Self>) {
        let Some(mut events) = self.book.servers().events() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            while let Some(event) = events.recv().await {
                let taken = this.update(cx, |this, cx| {
                    this.book.note(event);
                    this.refresh(cx);
                    cx.notify();
                });
                // The app is closing if the view is gone.
                if taken.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// Writes down where the user is and draws anew.
    fn changed(&mut self, cx: &mut Context<Self>) {
        self.device.store.save(&Saved {
            nav: self.nav.clone(),
            scheme: self.scheme,
        });
        cx.notify();
    }

    /// A tap that runs `run` on this view.
    fn tap(
        cx: &Context<Self>,
        run: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Tap {
        let view = cx.entity().downgrade();
        Rc::new(move |window, cx| {
            // The view is gone only when the app is, then nothing is left to change.
            let _ = view.update(cx, |this, cx| run(this, window, cx));
        })
    }

    /// A tap that changes where the user is.
    fn go(cx: &Context<Self>, change: impl Fn(&mut Nav) + 'static) -> Tap {
        Self::tap(cx, move |this, window, cx| {
            let before = this.nav.page().clone();
            change(&mut this.nav);
            this.arrive(&before, window, cx);
        })
    }

    /// Takes care of what a change of the page needs.
    fn arrive(&mut self, before: &Page, window: &mut Window, cx: &mut Context<Self>) {
        let page = self.nav.page().clone();
        if *before != page {
            self.rows.clear();
            self.list.reset(0);
            if page == Page::Search {
                let field = self.field.clone();
                field.update(cx, |field, cx| field.focus(window, cx));
            } else {
                window.focus(&self.focus, cx);
            }
            if *before == Page::Search && self.nav.query.is_empty() {
                self.field
                    .update(cx, |field, cx| field.set_value("", window, cx));
            }
            if matches!(before, Page::Setup(_)) {
                self.setup.drop_check();
            }
            if let Page::Reader(id) = page {
                self.open_mail(id, cx);
            }
            self.restart(cx);
        }
        self.changed(cx);
    }

    /// The step back of Android. `false` leaves it to Android.
    fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let before = self.nav.page().clone();
        let keyboard = window.insets().ime.bottom > px(0.);
        match self.nav.back(keyboard) {
            Back::Keyboard => window.focus(&self.focus, cx),
            Back::Handled => self.arrive(&before, window, cx),
            Back::Leave => return false,
        }
        true
    }

    /// Says `words` above the dock for a while.
    fn say(&mut self, words: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.notes += 1;
        let number = self.notes;
        self.note = Some((words.into(), number));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(NOTE_STAYS).await;
            // Gone with the app if that ended meanwhile.
            let _ = this.update(cx, |this, cx| {
                if this.note.as_ref().is_some_and(|note| note.1 == number) {
                    this.note = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    /// A tap on something that a later version brings.
    fn not_yet(cx: &Context<Self>) -> Tap {
        Self::tap(cx, |this, _, cx| this.say(strings::PHONE_NOT_YET, cx))
    }

    /// Switches to another color scheme and keeps it.
    fn use_scheme(&mut self, scheme: ColorScheme, cx: &mut Context<Self>) {
        self.scheme = scheme;
        apply(scheme, self.device.on_look, cx);
        self.changed(cx);
    }
}

fn apply(scheme: ColorScheme, on_look: fn(bool), cx: &mut gpui_kit::App) {
    let appearance = Appearance {
        scheme,
        ..Appearance::default()
    };
    theme::apply(appearance, cx);
    on_look(theme::current(cx).colors.is_light());
}
