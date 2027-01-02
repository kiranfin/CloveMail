//! What was just done, above the dock, with a way back.

use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    Styled as _, base::TestSupportExt as _, div, px,
};

use super::{
    buttons::{Tap, pill, tappable},
    sp,
};
use crate::{components::icon, theme};

/// A note that says `words`, with a button where something can be taken back.
pub fn undo_toast(
    words: impl Into<SharedString>,
    undo: Option<(SharedString, Tap)>,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let back = undo.map(|(label, on_tap)| {
        tappable("toast-undo", label.clone(), on_tap)
            .h(px(48.))
            .px(px(16.))
            .flex()
            .items_center()
            .text_color(c.accent)
            .child(label)
    });
    pill(cx)
        .id("phone-toast")
        .test_support()
        .h(px(52.))
        .pl(px(18.))
        .gap(px(10.))
        .text_size(sp(15.))
        .child(icon("check", c.ok).size(px(20.)))
        .child(div().flex_1().child(words.into()))
        .children(back)
        .into_any_element()
}
