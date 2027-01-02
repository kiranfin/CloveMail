//! The small pieces the pages of adding an address are made of.

use clove_ui::{
    components::{icon, phone::sp},
    theme,
};
use gpui_kit::{
    AnyElement, Context, FontWeight, IntoElement as _, ParentElement as _, Rgba, SharedString,
    Styled as _, div, px,
};

use super::Phone;

/// A short note below or above a field.
pub(super) fn quiet(words: impl Into<SharedString>, cx: &Context<Phone>) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    div()
        .px(px(18.))
        .text_size(sp(14.))
        .text_color(muted)
        .child(words.into())
        .into_any_element()
}

/// What has to be known before going on, or what went wrong.
pub(super) fn boxed(
    head: Option<SharedString>,
    words: SharedString,
    bad: bool,
    cx: &Context<Phone>,
) -> AnyElement {
    let c = theme::current(cx).colors.clone();
    let back = if bad {
        Rgba { a: 0.13, ..c.bad }
    } else {
        c.selection
    };
    let (glyph, ink) = if bad {
        ("warn", c.bad)
    } else {
        ("info", c.accent)
    };
    div()
        .mx(px(14.))
        .px(px(14.))
        .py(px(14.))
        .flex()
        .gap(px(11.))
        .rounded(px(22.))
        .bg(back)
        .child(icon(glyph, ink).size(px(20.)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(sp(15.))
                .children(head.map(|head| div().font_weight(FontWeight::SEMIBOLD).child(head)))
                .child(words),
        )
        .into_any_element()
}

pub(super) fn label(words: &'static str, cx: &Context<Phone>) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    div()
        .px(px(18.))
        .text_size(sp(14.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(muted)
        .child(words)
        .into_any_element()
}
