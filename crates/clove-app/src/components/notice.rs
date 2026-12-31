//! What fills a list when there is nothing to list: loading, empty or an error.

use gpui_kit::{
    AnyElement, App, IntoElement as _, ParentElement as _, SharedString, Styled as _, div, px,
};

use super::said::{announced, said};
use crate::theme;

/// A centered message with an optional way out. `bad` colors it as an error.
pub fn notice(
    message: impl Into<SharedString>,
    bad: bool,
    action: Option<AnyElement>,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let color = if bad { c.bad } else { c.muted };
    let words = said(message).text_color(color);
    let words = if bad { announced(words) } else { words };
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .px(px(24.))
        .pb(px(40.))
        .text_center()
        .child(words)
        .children(action)
        .into_any_element()
}
