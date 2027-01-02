//! The one view of the app: the frame around the pages, and what a tap changes.

mod dock;
mod due;
mod folders;
mod frame;
mod list;
mod mails;
mod reader;
mod search;
mod sheets;
mod side;
mod start;

use std::{rc::Rc, time::Duration};

use clove_core::{Appearance, ColorScheme};
use clove_ui::{
    components::{FieldEvent, FieldState, field_state, phone::Tap},
    strings, theme,
};
use gpui_kit::{
    Context, Entity, FocusHandle, ListAlignment, ListState, Pixels, Subscription, Window, px,
};

use crate::{
    nav::{Back, Nav, Page},
    sample::{self, Mail},
    saved::{Saved, Store},
};

/// What the phone says about itself.
#[derive(Debug, Clone)]
pub struct Device {
    /// Where the app keeps what it remembers.
    pub store: Store,
    /// How much larger than usual Android wants text.
    pub text_scale: f32,
    /// Room for bars of the system that the window does not report, for screenshots.
    pub bars: (Pixels, Pixels),
    /// Told whether the scheme is a light one, so that the icons of the system stay seen.
    pub on_look: fn(light: bool),
}

impl Default for Device {
    fn default() -> Self {
        Self {
            store: Store::default(),
            text_scale: 1.0,
            bars: (px(0.), px(0.)),
            on_look: |_| {},
        }
    }
}

/// A short note above the dock.
struct Note {
    words: gpui_kit::SharedString,
    /// The mails as they were before, to go back to.
    undo: Option<Vec<Mail>>,
    /// Which note it is, so that an old timer does not take a new one away.
    number: u64,
}

/// The app on the phone.
pub struct Phone {
    device: Device,
    nav: Nav,
    scheme: ColorScheme,
    mails: Vec<Mail>,
    note: Option<Note>,
    notes: u64,
    fetching: bool,
    list: ListState,
    rows: Vec<list::Row>,
    field: Entity<FieldState>,
    focus: FocusHandle,
    _typed: Subscription,
}

const NOTE_STAYS: Duration = Duration::from_secs(5);
const FETCH_TAKES: Duration = Duration::from_millis(1200);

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
                this.changed(cx);
            }
        });
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            device,
            nav,
            scheme,
            mails: sample::mails(),
            note: None,
            notes: 0,
            fetching: false,
            list: ListState::new(0, ListAlignment::Top, px(400.)),
            rows: Vec::new(),
            field,
            focus,
            _typed: typed,
        }
    }

    /// Where the user is.
    #[must_use]
    pub fn nav(&self) -> &Nav {
        &self.nav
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
            if *before == Page::Search {
                self.field
                    .update(cx, |field, cx| field.set_value("", window, cx));
            }
            if let Page::Reader(id) = page {
                self.read(id);
            }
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
    fn say(
        &mut self,
        words: impl Into<gpui_kit::SharedString>,
        undo: Option<Vec<Mail>>,
        cx: &mut Context<Self>,
    ) {
        self.notes += 1;
        let number = self.notes;
        self.note = Some(Note {
            words: words.into(),
            undo,
            number,
        });
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(NOTE_STAYS).await;
            // Gone with the app if that ended meanwhile.
            let _ = this.update(cx, |this, cx| {
                if this.note.as_ref().is_some_and(|note| note.number == number) {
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
        Self::tap(cx, |this, _, cx| {
            this.say(strings::PHONE_NOT_YET, None, cx);
        })
    }

    /// Pretends to ask the servers, as there are none yet.
    fn fetch(&mut self, cx: &mut Context<Self>) {
        if self.fetching {
            return;
        }
        self.fetching = true;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(FETCH_TAKES).await;
            let _ = this.update(cx, |this, cx| {
                this.fetching = false;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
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
