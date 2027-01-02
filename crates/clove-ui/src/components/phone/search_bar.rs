//! The search field of the phone, in reach of the thumb, with the way out beside it.

use gpui_kit::{
    AnyElement, App, Entity, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, base::TestSupportExt as _, component::input::Input, div, px,
};

use super::{
    DOCK_HEIGHT,
    buttons::{Tap, pill, round_button},
    sp,
};
use crate::{
    components::{FieldState, icon},
    theme,
};

/// The field in `state`, named `label`; `close` names the button that ends the search.
pub fn search_bar(
    state: &Entity<FieldState>,
    label: SharedString,
    close: SharedString,
    on_close: Tap,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let field = pill(cx)
        .id("phone-search")
        .test_support()
        .flex_1()
        .h(px(DOCK_HEIGHT))
        .pl(px(18.))
        .pr(px(8.))
        .gap(px(8.))
        .text_size(sp(17.))
        .child(icon("search", c.muted).size(px(20.)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(Input::new(state).aria_label(label).appearance(false)),
        );
    let out = round_button(
        "search-close",
        "down",
        close,
        DOCK_HEIGHT,
        true,
        on_close,
        cx,
    );
    div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(field)
        .child(out)
        .into_any_element()
}
