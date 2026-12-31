//! What a view shows instead of its content: under way, nothing to show and failed.

use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement as _,
    ParentElement as _, SharedString, Styled as _, base::TestSupportExt as _, div, px,
};

use super::{
    ActionButton, Appear,
    said::{announced, said},
};
use crate::theme;

/// How far it rises while it appears.
const RISE: f32 = 14.;

/// A centered heading with explanations and the ways out.
pub fn state_screen(
    id: &'static str,
    picture: Option<AnyElement>,
    heading: impl Into<SharedString>,
    details: impl IntoIterator<Item = SharedString>,
    buttons: Vec<ActionButton>,
    cx: &App,
) -> AnyElement {
    screen_of(id, picture, heading, details, buttons, false, cx)
}

/// The same for something that failed, which a screen reader says at once.
pub fn failure_screen(
    id: &'static str,
    picture: Option<AnyElement>,
    heading: impl Into<SharedString>,
    details: impl IntoIterator<Item = SharedString>,
    buttons: Vec<ActionButton>,
    cx: &App,
) -> AnyElement {
    screen_of(id, picture, heading, details, buttons, true, cx)
}

fn screen_of(
    id: &'static str,
    picture: Option<AnyElement>,
    heading: impl Into<SharedString>,
    details: impl IntoIterator<Item = SharedString>,
    buttons: Vec<ActionButton>,
    failed: bool,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let detail = |text: SharedString| said(text).max_w(px(440.));
    let title = said(heading);
    let title = if failed { announced(title) } else { title };
    let screen = div()
        .id(id)
        .test_support()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.))
        .p(px(20.))
        .text_center()
        .text_color(c.muted)
        .children(picture)
        .child(
            title
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c.text),
        )
        .children(details.into_iter().map(detail))
        .child(div().flex().gap(px(8.)).mt(px(4.)).children(buttons));
    let frame = div().flex_1().min_w_0().min_h_0().flex().flex_col();
    let arrives = Appear::new(
        ElementId::Name(format!("{id}-in").into()),
        frame.child(screen),
    )
    .rising(RISE);
    arrives.into_any_element()
}
