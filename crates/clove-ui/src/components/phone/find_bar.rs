//! Looking through an open mail, right above the keyboard: the field, which match of how
//! many, the arrows and the way out.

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
    components::{FieldState, said::told},
    strings, theme,
};

/// What the buttons of the bar do.
pub struct FindTaps {
    /// To the match before.
    pub before: Tap,
    /// To the next one.
    pub next: Tap,
    /// Ends the search.
    pub close: Tap,
}

/// The field in `state`, with `count` saying which match of how many.
pub fn find_bar(
    state: &Entity<FieldState>,
    count: SharedString,
    taps: FindTaps,
    cx: &App,
) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    let field = div().flex_1().min_w_0().child(
        Input::new(state)
            .aria_label(strings::FIND_IN_MAIL.get())
            .appearance(false),
    );
    let bar = pill(cx)
        .id("phone-find")
        .test_support()
        .w_full()
        .h(px(DOCK_HEIGHT))
        .pl(px(18.))
        .pr(px(4.))
        .gap(px(4.))
        .text_size(sp(16.))
        .child(field)
        .child(
            told(div().id("find-count"), count.clone())
                .test_support()
                .text_size(sp(13.))
                .text_color(muted)
                .child(count),
        )
        .child(round_button(
            "find-before",
            "up",
            strings::FIND_BEFORE,
            44.,
            false,
            taps.before,
            cx,
        ))
        .child(round_button(
            "find-next",
            "down",
            strings::FIND_NEXT,
            44.,
            false,
            taps.next,
            cx,
        ))
        .child(round_button(
            "find-close",
            "close",
            strings::FIND_CLOSE,
            44.,
            false,
            taps.close,
            cx,
        ));
    bar.into_any_element()
}
