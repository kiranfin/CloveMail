//! A line above a text that says something about it, with what can be done.

use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, base::TestSupportExt as _, div, px,
};

use super::{
    icon::icon,
    said::{announced, said},
};
use crate::theme;

/// `text` behind the sign `glyph`, and `action` at the right.
#[must_use]
pub fn banner(
    id: impl Into<ElementId>,
    glyph: &'static str,
    text: impl Into<SharedString>,
    action: Option<AnyElement>,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    // A warning is said when it appears, the other lines are read on the way.
    let words = said(text).flex_1().min_w_0();
    let words = if glyph == "warn" {
        announced(words)
    } else {
        words
    };
    div()
        .id(id)
        .test_support()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(10.))
        .px(px(12.))
        .py(px(6.))
        .rounded(px(theme::current(cx).radii.control))
        .bg(c.control)
        .child(icon(glyph, c.muted))
        .child(words)
        .children(action)
        .into_any_element()
}
