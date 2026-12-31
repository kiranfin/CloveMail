//! All keys on one page, made from the table of shortcuts.

use gpui_kit::{
    App, Context, EventEmitter, FocusHandle, Focusable, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, ScrollHandle, Styled as _, Window, base::TestSupportExt as _, div,
    px,
};

use crate::{
    components::{Modal, Scrolled, said, scroll_by_key},
    shortcuts::{self, Place},
    strings, theme,
};

/// The two columns, each with its groups.
const COLUMNS: [&[(Place, strings::Text)]; 2] = [
    &[(Place::Anywhere, strings::KEYS_ANYWHERE)],
    &[
        (Place::List, strings::KEYS_LIST),
        (Place::Reader, strings::KEYS_READER),
        (Place::Start, strings::KEYS_START),
        (Place::Drafts, strings::KEYS_DRAFTS),
        (Place::Tree, strings::KEYS_TREE),
        (Place::Composer, strings::KEYS_COMPOSER),
    ],
];

/// The overview was closed.
pub(crate) struct KeysClosed;

impl EventEmitter<KeysClosed> for KeysOverview {}

pub(crate) struct KeysOverview {
    focus: FocusHandle,
    scroll: ScrollHandle,
}

impl KeysOverview {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
        }
    }

    pub(crate) fn take_keys(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
    }
}

fn group(place: Place, heading: strings::Text, cx: &App) -> impl IntoElement + use<> {
    let c = &theme::current(cx).colors;
    let rows = shortcuts::of(place).enumerate().map(|(at, one)| {
        div()
            .id(("key-row", at))
            .flex()
            .justify_between()
            .gap(px(12.))
            .py(px(2.))
            .child(said(one.label.get()).min_w_0())
            .child(
                said(shortcuts::keys_in_words(one))
                    .flex_shrink_0()
                    .max_w(px(220.))
                    .text_color(c.muted),
            )
    });
    div()
        .id(("key-group", place as usize))
        .flex()
        .flex_col()
        .pb(px(14.))
        .child(
            said(heading.get())
                .pb(px(4.))
                .font_weight(gpui_kit::FontWeight::SEMIBOLD),
        )
        .children(rows)
}

impl Focusable for KeysOverview {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for KeysOverview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let closed = cx.entity().downgrade();
        let close = move |_: &mut Window, cx: &mut App| {
            // The window is closing if the overview is gone.
            let _ = closed.update(cx, |_, cx| cx.emit(KeysClosed));
        };
        let columns = COLUMNS.map(|groups| {
            let groups = groups.iter();
            let groups = groups.map(|&(place, heading)| group(place, heading, cx));
            div().flex_1().min_w_0().flex().flex_col().children(groups)
        });
        let both = div()
            .id("keys-overview")
            .test_support()
            .flex()
            .gap(px(32.))
            .p(px(20.))
            .children(columns);
        let page = Scrolled::tracked("keys-scroll", div().child(both), &self.scroll)
            .flex_1()
            .min_h_0();
        let body = div()
            .size_full()
            .flex()
            .flex_col()
            .on_key_down(
                cx.listener(|this: &mut Self, event: &gpui_kit::KeyDownEvent, _, cx| {
                    if scroll_by_key(&this.scroll, &event.keystroke.key) {
                        cx.notify();
                    }
                }),
            )
            .child(page);
        Modal::new(strings::KEYS_TITLE.get(), &self.focus, close).child(body)
    }
}
